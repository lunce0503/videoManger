# videoManager

Rust 데몬이 영상 수신과 세션 상태를 관리합니다. 브라우저 관리 화면을 닫아도 수신과 Windows 오버레이가 유지됩니다. Windows에서는 별도 PowerShell 5.1 WinForms 프로세스가 트레이와 창을 담당합니다.

## 바로 실행

Rust stable과 Cargo를 설치하고 저장소 루트에서 `cargo run -p video-manager`를 실행하세요. 터미널에 출력된 전체 URL을 브라우저에서 엽니다. 개발 실행 중에는 터미널을 유지하세요. Ctrl+C로 데몬을 종료합니다.

1. 기기 이름을 입력하고 **등록**을 누릅니다. 새 세션은 즉시 수신 대기 상태가 됩니다.
2. 등록한 기기를 선택해 **기기 키 복사**를 누릅니다.
3. 웹캠이 있는 컴퓨터에서 아래 명령을 실행하고 키를 붙여넣습니다. Ctrl+C로 송신을 종료합니다.

```sh
python -m pip install opencv-python
python examples/camera.py
```

Windows에서는 **오버레이 표시**로 선택한 영상 하나를 항상 위에 띄울 수 있습니다. 동시에 최대 16개 기기를 등록할 수 있습니다. 3초간 프레임이 없으면 대기로 표시하며 창을 숨깁니다. 세션 중지는 수신을 차단하고 마지막 프레임을 비웁니다. 기기 삭제는 키를 폐기합니다.

## Windows 로그인 자동 실행

Rust MSVC 빌드 환경과 로컬 PowerShell 스크립트 실행이 허용된 계정이 필요합니다. 개발 데몬을 종료한 뒤 PowerShell에서 실행합니다.

```powershell
.\platform\windows\install.ps1
```

현재 사용자 로그인 시 작업 스케줄러가 release 실행 파일을 시작합니다. 저장소와 target/release 경로를 유지하세요. 트레이 아이콘을 더블클릭하면 관리 화면이 열립니다. 비정상 종료 시 1분 간격으로 최대 10회 재시작합니다. 로그아웃 시 실행이 끝납니다. 트레이 스크립트가 차단되면 개발 실행으로 관리 URL을 확인하세요.

자동 실행을 제거하려면 다음 명령을 실행합니다. 저장된 설정은 유지됩니다.

```powershell
Stop-ScheduledTask -TaskName "videoManager-$env:USERNAME"
Unregister-ScheduledTask -TaskName "videoManager-$env:USERNAME"
```

## 외부 기기와 API

기본 수신 주소는 127.0.0.1:7811입니다. 외부 송신은 신뢰할 수 있는 VPN 인터페이스 주소 등으로 VM_BIND를 지정하고 데몬을 다시 시작하세요. 예를 들어 PowerShell에서 `$env:VM_BIND='10.0.0.5:7811'` 설정 후 개발 실행하고 송신기에서 `python examples/camera.py 10.0.0.5:7811`을 실행합니다. 예약 작업은 사용자 환경 변수에 설정하고 다시 로그인하세요. 방화벽은 필요한 송신 장치에만 허용하세요. HTTP 자체에 암호화가 없어 공용망에 노출하면 키와 영상이 유출될 수 있습니다.

- 송신기는 JPEG마다 PUT /frame 요청에 Authorization 헤더로 Bearer 기기키를 전송합니다. 최대 2 MiB, 각 변 1920 이하, 총 2,073,600픽셀 이하입니다. 성공은 204이며 과부하 시 429입니다.
- 관리용 127.0.0.1:7810은 Bearer 관리자키를 사용합니다. GET /state, GET /frame/{기기키}, POST /command를 지원합니다. JSON 예시는 `{"op":"stop","id":"기기키"}`입니다. 전체 명령은 crates/daemon/src/main.rs의 Command를 참고하세요.
- 관리자 URL과 상태 파일에는 비밀 키가 있으므로 공유하지 마세요. 기본 저장 위치는 Windows의 %LOCALAPPDATA%\.videoManager 또는 기타 OS의 ~/.videoManager 아래 state.json입니다. VM_HOME으로 변경할 수 있습니다.
- 재시작 시 등록 정보, 수신 활성 상태, 오버레이 선택과 불투명도를 복원합니다. 영상은 메모리에 최신 한 장만 유지하며 송신기가 다시 연결해야 합니다. 데몬은 JPEG를 디코딩해 검증하고 원본 JPEG를 화면에 전달합니다. 오디오, 녹화, RTSP는 지원하지 않습니다.

## 검증

`python tests/smoke.py`로 임시 상태 디렉터리에서 데몬을 실행해 인증, 영상 송수신, 중지 및 복원을 검사합니다. 기본 포트 두 개가 비어 있어야 합니다.
