<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Windows 11에서도 타일을 원하는 대로 배치하는 시작 메뉴를 만나보세요.</strong><br>
  중국어 앱 이름을 병음으로 검색하고 자주 쓰는 도구를 손에 익은 자리에 두세요.
</p>

<p align="center">
  <img src="docs/badges/version.svg" alt="version v0.16.1">
  <img src="docs/badges/windows.svg" alt="Windows 11 x64">
  <img src="docs/badges/rust.svg" alt="built with Rust">
  <img src="docs/badges/render.svg" alt="UI Direct2D">
  <img src="docs/badges/size.svg" alt="exe 3.61 MiB">
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="license AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.fr.md">Français</a> ·
  <strong>한국어</strong>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/menu-dark.gif">
    <img src="docs/images/menu-light.gif" width="860" alt="시작 버튼에서 Luma 메뉴가 펼쳐지고 은은한 빛이 포인터를 따라 움직인 뒤 메뉴가 다시 시작 버튼으로 접힙니다.">
  </picture>
</p>

<p align="center">
  <a href="#시작하기">시작하기</a> ·
  <a href="#기능-살펴보기">기능 살펴보기</a> ·
  <a href="#자주-묻는-질문">자주 묻는 질문</a> ·
  <a href="#소스에서-빌드하기">소스에서 빌드하기</a> ·
  <a href="docs/guide.md">사용 설명서(중국어 간체)</a>
</p>

## 시작하기

**[Luma.exe 다운로드 · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

다운로드한 `Luma.exe`를 두 번 클릭하면 Luma가 실행됩니다. 아이콘은 실행 파일에 포함되어 있습니다. 별도 설치나 추가 파일은 필요하지 않습니다. [소스에서 직접 빌드](#소스에서-빌드하기)할 수도 있습니다.

Luma는 위에 나열된 10개 언어를 지원합니다. 기본값인 ‘시스템 언어 사용’을 선택하면 Windows 표시 언어를 따르며, 지원하지 않는 언어인 경우 영어로 표시됩니다. 가이드 상단의 지구본 아이콘을 눌러 언어를 바꾸세요. 변경 사항은 즉시 적용되고 시작 설정과 별도로 저장됩니다. 미리 보기 모드에서는 저장되지 않습니다.

처음 실행하면 ‘시작 설정’에서 메뉴를 여는 방법을 선택한 뒤 ‘시작하기’를 클릭하세요. 처음에는 Windows 시작 메뉴를 그대로 두고 사용해 보세요. 앱 이름을 입력한 뒤 <kbd>Enter</kbd>를 누르면 앱이 열립니다.

| 시작 설정 | Luma 열기 및 닫기 | 작업 표시줄에서 시작 버튼을 클릭하면 |
| --- | --- | --- |
| Windows 시작 메뉴 유지(새로 설치할 때 기본값) | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | Windows 시작 메뉴가 열립니다 |
| 시작 메뉴 대체 | <kbd>Win</kbd> 또는 <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | Luma가 열리거나 닫힙니다 |

**시작 메뉴를 대체한 뒤에는 <kbd>Win</kbd>만 누르면 됩니다.** 이 모드에서는 <kbd>Ctrl</kbd> + <kbd>Win</kbd>으로 Luma가 열리지 않습니다. 언어나 시작 방식을 바꾸려면 오른쪽 위 톱니바퀴를 클릭하고 ‘언어, 시작 설정 및 사용 가이드’에서 설정을 변경하세요. ‘Luma 종료’를 선택해 종료해도 Windows 시작 메뉴가 즉시 복원됩니다.

## Luma를 사용하는 이유

- **위치가 기억나면 타일을 클릭하세요.** 터미널과 편집기를 나란히 놓고 시계는 가로로 넓게 설정하세요. 나중에 추가할 도구를 위해 한 칸을 비워 둬도 좋습니다. 다음에 열 때도 그대로 유지됩니다.
- **이름이 기억나면 바로 입력하세요.** `계산기` 또는 `calc`를 입력하면 계산기를 찾을 수 있습니다. 새로 설치한 앱은 ‘최근 추가한 앱’에 표시됩니다. ‘A–Z’를 눌러 원하는 글자로 바로 이동할 수도 있습니다.
- **한 검색창에서 앱과 파일을 찾으세요.** <kbd>Enter</kbd>를 누르면 선택한 앱이 열리고 <kbd>Ctrl</kbd> + <kbd>Enter</kbd>를 누르면 파일 이름이 [Arke](https://github.com/Koimsurai/Arke)로 전달됩니다. Luma가 별도로 파일 색인을 만들 필요가 없습니다.
- **메뉴가 현재 화면의 시작 버튼에서 펼쳐지고 다시 그 자리로 접힙니다.** **시각 효과**에서 지니 효과를 끌 수 있습니다. Windows에서 애니메이션을 끄면 이 효과도 자동으로 생략됩니다.
- **메뉴를 닫으면 그래픽 리소스가 자동으로 해제됩니다.** Rust, Direct2D, DirectWrite로 화면을 그리므로 WebView2가 필요하지 않습니다. 유리 효과, 포인터가 가까워질 때 나타나는 빛 효과, 드래그 시 타일이 자리를 내주는 효과를 각각 끌 수 있습니다.
- **자주 쓰는 기능은 하단에 모았습니다.** 바탕 화면, 다운로드, 문서, 사진 폴더를 한 번의 클릭으로 엽니다. 전원 메뉴에서 잠금, 최대 절전 모드, 시스템 종료, 다시 시작을 선택할 수 있습니다.

## 기능 살펴보기

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="jsq를 입력해 계산기를 찾은 다음 报告.pdf를 입력하고 Ctrl + Enter로 파일 검색"><br>
      <strong>병음 검색과 파일 검색</strong><br>
      병음의 첫 글자만 입력해 앱 목록을 좁혀 보세요. 파일을 찾을 때는 ‘Arke로 파일 검색’을 클릭하면 Arke에서 결과가 열립니다.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="파일 탐색기 타일을 드래그하면 옆에 있던 설정 타일이 빈자리로 이동"><br>
      <strong>드래그하면 옆 타일이 자리를 내줍니다</strong><br>
      왼쪽 목록에서 앱을 그룹으로 끌어오세요. 마우스 오른쪽 버튼을 클릭해 작게, 보통, 넓게, 크게 중에서 선택합니다. 마우스 버튼을 놓으면 저장되고 Esc를 누르면 취소됩니다.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="투명도와 흐림 정도를 차례로 조절하면 유리 너머로 보이는 산의 모습이 달라짐"><br>
      <strong>바탕 화면에 맞춰 유리 효과 조절</strong><br>
      두 슬라이더로 배경의 투명도와 흐림 정도를 따로 조절합니다. 메뉴의 밝은 테마와 어두운 테마는 Windows 설정을 따릅니다.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Windows 시작 메뉴를 유지할 때는 Ctrl과 Win을 함께 누르고 대체한 후에는 Win만 누르는 모습"><br>
      <strong>익숙한 단축키 선택</strong><br>
      Ctrl + Win으로 먼저 써 보고 시작 버튼으로 Luma를 열지 결정하세요. 로그인 시 자동 실행은 따로 설정할 수 있습니다.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma 메뉴가 시작 버튼에서 펼쳐지고 닫힐 때 곡선을 그리며 원래 위치로 돌아가는 모습">
    </td>
    <td width="50%" valign="middle">
      <strong>지니 효과</strong><br>
      시작 버튼이 왼쪽에 있든 가운데에 있든 메뉴는 그 위치에서 펼쳐집니다. 앱을 실행하거나 메뉴를 닫으면 메뉴가 곡선을 그리며 시작 버튼으로 돌아갑니다. 슬라이더로 0.5배부터 2.0배까지 속도를 조절하며 변화를 바로 확인하세요. 기본 속도는 0.6배입니다.<br><br>
      <strong>미리 보기 및 속도 조절</strong> · Luma 소개 → 지니 효과<br>
      <strong>켜기 및 끄기</strong> · 톱니바퀴 → 시각 효과 → 지니 효과
    </td>
  </tr>
</table>

위 애니메이션은 Luma의 시작 안내에 나오는 장면입니다. 톱니바퀴 메뉴에서 ‘언어, 시작 설정 및 사용 가이드 → Luma 소개’를 선택하면 언제든지 다시 볼 수 있습니다.

### Arke로 파일 검색하기

1. [Arke 파일 관리자](https://github.com/Koimsurai/Arke)를 설치하고 ‘설정 → 검색’을 엽니다. 아래 항목 이름은 Arke 0.15.1의 중국어 간체 화면을 기준으로 합니다.
2. ‘搜索整台电脑’를 켜서 PC 전체 검색을 활성화한 다음 ‘要搜索的驱动器’에서 로컬 고정 드라이브를 하나 이상 선택합니다.
3. Luma에 `报告.pdf` 같은 파일 이름이나 검색어를 입력하고 <kbd>Ctrl</kbd> + <kbd>Enter</kbd>를 누릅니다.

Luma는 사용자가 직접 파일 검색을 요청할 때만 [Arke 명령줄 인터페이스](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md)를 통해 검색어를 전달합니다. 파일 색인과 검색 결과는 Arke에서 관리합니다. Arke를 설치하지 않아도 앱 검색은 사용할 수 있습니다.

## 자주 묻는 질문

<details>
<summary><strong>메뉴를 읽을 수 없을 때 한국어로 돌아가려면 어떻게 하나요?</strong></summary>

Luma 폴더에서 PowerShell을 열고 `.\Luma.exe --guide`를 실행하세요. 가이드 왼쪽 위 Luma 옆의 지구본 아이콘을 클릭하고 **한국어**를 선택하세요. 목록의 첫 번째 항목을 선택하면 **시스템 언어 사용**으로 돌아갑니다.

앱 이름은 Windows에서 가져옵니다. 기본 타일 그룹 이름은 선택한 언어로 바뀌며 직접 지정한 그룹 이름은 그대로 유지됩니다.

<img src="docs/images/language-menu.png" width="720" alt="첫 번째 항목이 시스템 언어인 Luma 언어 선택 목록">

</details>

<details>
<summary><strong>Luma 업데이트를 확인하거나 자동 확인을 끄려면 어떻게 하나요?</strong></summary>

톱니바퀴 메뉴 하단의 버전 번호 옆에서 업데이트를 직접 확인하세요. 톱니바퀴에 빨간 점이 표시되면 새 정식 버전이 있다는 뜻입니다. 변경 사항을 읽고 24시간 후에 다시 알림을 받거나 다음 버전이 나올 때까지 이번 버전을 건너뛸 수 있습니다. 직접 확인하면 건너뛴 버전도 다시 표시됩니다.

자동 확인은 기본으로 켜져 있습니다. Luma는 시작하고 30초 뒤에 백그라운드에서 [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases)를 확인하며 이후 24시간마다 확인합니다. 자동 확인에 실패해도 알림이 표시되지 않습니다. 끄려면 가이드의 ‘시작 설정’에서 자동 확인을 끄고 ‘시작하기’를 눌러 저장하세요.

GitHub 릴리스 페이지는 버튼을 누를 때만 열립니다. Luma는 업데이트를 자동으로 다운로드하거나 설치하지 않습니다. 확인할 때 로컬 파일, 앱 목록, 검색어를 전송하지 않습니다. 미리 보기 및 진단 모드에서는 GitHub에 연결하지 않습니다. 업데이트 상태는 `updates-v1.json`에 저장됩니다.

</details>

<details>
<summary><strong>Windows 시작 메뉴를 복원하거나 Luma를 종료하려면 어떻게 하나요?</strong></summary>

‘언어, 시작 설정 및 사용 가이드’에서 ‘Windows 시작 메뉴 유지’를 선택하고 ‘시작하기’를 클릭하세요. 다음 로그인 때도 Luma가 실행되지 않도록 하려면 먼저 ‘Windows 시작 시 실행’을 끄고 저장한 다음 톱니바퀴 메뉴에서 ‘Luma 종료’를 선택하세요.

단축키가 작동하지 않으면 `Luma.exe`를 다시 실행해 메뉴를 열거나 프로그램 폴더에서 `.\Luma.exe --quit`를 실행해 종료할 수 있습니다.

</details>

<details>
<summary><strong>방금 설치한 앱이 보이지 않는 이유는 무엇인가요?</strong></summary>

Luma는 시작 메뉴 바로 가기와 Windows 앱 패키지의 변경 사항을 감지합니다. Windows에서 앱 등록이 끝나면 목록이 자동으로 갱신됩니다. 톱니바퀴 메뉴에서 ‘앱 목록 새로 고침’을 클릭해 직접 새로 고칠 수도 있습니다. 시작 메뉴에 등록되지 않은 포터블 프로그램은 표시되지 않을 수 있습니다.

</details>

<details>
<summary><strong>‘Arke로 파일 검색’ 버튼이 보이지 않아요.</strong></summary>

Arke에서 PC 전체 검색을 켜고 검색할 드라이브를 선택했는지 확인하세요. 그런 다음 Luma 검색창을 비우고 검색어를 다시 입력하세요. Luma는 Arke 설치 기록과 기본 설치 폴더를 확인하므로 다른 폴더에 둔 포터블 버전은 감지하지 못할 수 있습니다.

</details>

<details>
<summary><strong>메뉴를 닫아도 작업 관리자에 Luma가 남아 있는 이유는 무엇인가요?</strong></summary>

Luma는 백그라운드에서 단축키 입력을 기다리며 앱 색인과 원본 아이콘을 유지합니다. 메뉴를 닫은 상태로 3초가 지나면 큰 비트맵을 해제하고, 15초가 지나면 텍스트 레이아웃 캐시와 유리 효과 레이어도 해제합니다. 곧바로 다시 열면 기존 리소스를 재사용할 수 있습니다.

</details>

<details>
<summary><strong>타일 배치와 설정은 어디에 저장되나요?</strong></summary>

파일 탐색기 주소 표시줄에 `%LOCALAPPDATA%\LumaStart`를 입력하세요. 타일 배치를 백업하려면 `layout-v2.json`을 복사하세요. 표시 언어, 모양, 메뉴를 여는 방식, 최근에 추가한 앱 기록도 이 폴더에 각각 저장됩니다. 자동 실행은 현재 사용자의 Windows 시작 프로그램 항목에서 관리합니다.

</details>

## 소스에서 빌드하기

Windows 11 x64에 Rust 안정 버전(MSVC)과 Visual Studio C++ Build Tools(Windows SDK 포함)을 설치하고 프로젝트 루트 폴더에서 다음 PowerShell 명령을 실행하세요.

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## 문서와 피드백

<a href="docs/images/menu-light.png">밝은 테마</a> · <a href="docs/images/menu-dark.png">어두운 테마</a>

[사용 설명서(중국어 간체)](docs/guide.md) · [호환성 및 진단](docs/guide.md#兼容性与诊断) · [타사 라이선스 고지](THIRD-PARTY.txt)

[기여 가이드](CONTRIBUTING.md) · [행동 강령](CODE_OF_CONDUCT.md) · [보안 문제 신고](SECURITY.md)

문제를 제보할 때는 Luma 버전, Windows 버전, 메뉴를 여는 방식과 문제를 재현하는 단계를 알려 주세요. 화면 표시 문제라면 디스플레이 배율과 켜 둔 시각 효과도 함께 적어 주세요. 스크린샷이나 진단 로그를 공유하기 전에 개인 정보가 포함되어 있는지 확인하세요.

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## 라이선스

Luma는 [GNU Affero General Public License 버전 3](LICENSE)으로만 배포됩니다(`AGPL-3.0-only`).
