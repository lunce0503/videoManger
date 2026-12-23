"""Run from the repository root with ports 7810 and 7811 available."""
import http.client
import json
import os
import subprocess
import tempfile
from pathlib import Path

def request(path, key, body=None, expected=200, media=False):
    conn = http.client.HTTPConnection('127.0.0.1', 7811 if media else 7810, timeout=5)
    headers = {'Authorization': 'Bearer '+key, 'Content-Type': 'image/jpeg' if media else 'application/json'}
    if isinstance(body, dict):
        body = json.dumps(body)
    conn.request('PUT' if media else 'POST' if body else 'GET', '/'+path, body, headers)
    response = conn.getresponse()
    data = response.read()
    conn.close()
    assert response.status == expected, (response.status, data)
    return data

subprocess.run(['cargo','build','--workspace'],check=True)
with tempfile.TemporaryDirectory() as home:
    sample = Path(home)/'test.jpg'
    subprocess.run(['cargo','run','--example','sample','--',sample],check=True)
    jpeg = sample.read_bytes()
    for run in range(2):
        p = subprocess.Popen(['target/debug/video-manager'],stdout=subprocess.PIPE,
                             env=dict(os.environ,VM_HOME=home,VM_BIND='127.0.0.1:7811'))
        try:
            admin = p.stdout.readline().decode().strip().split('#')[1]
            request('state','wrong',expected=401)
            if not run:
                request('command',admin,dict(op='register',name='카메라'),204)
                key = next(iter(json.loads(request('state',admin))['devices']))
                request('command',admin,dict(op='overlay',id=key,opacity=70),204)
            state = json.loads(request('state',admin))
            assert state['overlay']==key and state['opacity']==70
            request('frame','wrong',jpeg,403,True)
            request('frame',key,b'invalid',400,True)
            request('frame',key,jpeg,204,True)
            assert request('frame/'+key,admin)==jpeg
            if run:
                request('command',admin,dict(op='stop',id=key),204)
                request('frame',key,jpeg,403,True)
                request('frame/'+key,admin,expected=404)
        finally:
            p.kill()
            p.wait()
print('PASS')
