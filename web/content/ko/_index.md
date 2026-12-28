+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: 폼을 망가뜨리는 테스트 데이터"
description = "단축키 하나로 어떤 입력란에든 까다로운 테스트 값을 입력하세요. 보이지 않는 공백, 존재하지 않는 날짜, 수식, 긴 텍스트까지. 무료 오픈 소스이며 Windows, macOS, Linux에서 동작합니다."

[hero]
eyebrow = "GUI + CLI"
title = "폼은 잘 동작합니다."
turn = "누군가 이것을 입력하기 전까지는."
lead = "**Naughty Keyboard**는 단축키 하나로 다음 까다로운 값을 눈앞의 입력란에 입력합니다. 카탈로그에는 {packs}개 팩에 {values}개의 값이 있고, 값마다 무엇을 자주 망가뜨리는지와 올바른 앱은 어떻게 하는지가 적혀 있습니다."
facts = [
  "무료 오픈 소스, GPL-3.0",
  "사용 정보 수집 없음, 네트워크 연결 없음",
  "Windows, macOS, Linux에서 입력",
]
chord_says = "다음 값을 입력합니다"
rows_label = "네 가지 값과 폼에 일어나는 일"
rows = [
  { ref = "magic-values/word-null", says = "빈 값으로 돌아옵니다" },
  { ref = "export-breakers/formula-equals", says = "수식으로 내보내집니다" },
  { ref = "dates-impossible/feb-30", says = "3월 2일이 됩니다" },
  { ref = "whitespace/trailing-space", says = "계정을 찾을 수 없습니다" },
]

[tools]
eyebrow = "온라인 도구"
title = "설치 없이 여기서 바로 텍스트를 확인하세요"
text = "숨은 문자를 찾고, 글자 수를 세고, 똑같아 보이는 두 텍스트를 비교하고, 정확한 길이의 텍스트를 만들 수 있습니다. 도구는 브라우저 안에서 동작하며 텍스트는 페이지를 벗어나지 않습니다."

[catalogue]
eyebrow = "카탈로그"
title = "폼이 아직 만나 보지 못한 값"
text = "기발하지도 않고 비밀도 아닙니다. 대부분은 실제 사용자와 실제 데이터에서 왔고, 몇 가지는 잘 알려진 이스케이프 검사입니다. 지루하기 때문에 아무도 직접 입력하지 않을 뿐입니다."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "텍스트 입력란 테스트케이스, 값 하나하나" }

[steps]
eyebrow = "사용 방법"
title = "세 단계, 커서는 입력란에 그대로"
items = [
  { title = "입력란을 클릭합니다", text = "브라우저, 데스크톱 프로그램, 터미널 등 어떤 앱이든 됩니다." },
  { title = "누릅니다", chord = "Alt+Shift+N", text = "팔레트가 줄을 비우고 팩의 다음 값을 입력합니다. 키보드 포커스를 가져가지 않으므로 커서는 놓아둔 자리에 그대로 있습니다." },
  { title = "결과를 봅니다", text = "값이 무언가를 망가뜨리면 [[Alt+Shift+B]]가 이슈에 붙여 넣을 보고서를 복사합니다. 어떤 값인지, 어떻게 입력했는지, 길이가 얼마인지, 끝까지 들어갔는지가 담깁니다." },
]

[packs]
eyebrow = "팩 {packs}개, 값 {values}개"
title = "테스트하는 대상에 맞는 팩을 고르세요"
text = "값마다 무엇을 자주 망가뜨리는지와 올바른 앱은 어떻게 하는지가 적혀 있습니다. 팩은 CC BY 4.0에 따라 무료로 쓸 수 있습니다."
link = "모든 팩과 값"

[cli]
eyebrow = "명령줄"
title = "스크립트에서도 쓸 수 있습니다"
text = "`nkb`는 어떤 팩이든 JSON, CSV 또는 한 줄에 값 하나씩 출력합니다. 이스케이프할 수도, 그대로 둘 수도 있습니다. 값은 표준 출력으로, 보고는 표준 오류로 나가므로 리디렉션한 파일에는 값만 남습니다. 명령마다 종료 코드가 있어 CI 파이프라인이 그것으로 판단할 수 있습니다."
link = "모든 명령과 옵션"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "절대 하지 않는 일"
title = "다른 창에 입력하는 도구는 신뢰를 얻어야 합니다"
text = "항목 하나하나가 약속이며, 대부분은 저장소의 테스트가 지킵니다. 약속이 깨지면 빌드가 실패합니다."
link = "무엇을 읽고 쓰는지, 그리고 확인하는 방법"
items = [
  { title = "네트워크를 쓰지 않음", text = "사용 정보 수집도, 업데이트 확인도 없으며 실행 중에 아무것도 내려받지 않습니다." },
  { title = "창의 내용을 읽지 않음", text = "포커스가 있는 컨트롤의 종류와 그 프로그램의 파일 이름만 봅니다. 제목, 텍스트, 값은 절대 읽지 않습니다." },
  { title = "클립보드는 요청할 때만", text = "보고서, 클립보드 모드, Copy 버튼이 클립보드에 쓰고, Tools 창의 입력 상자 하나가 붙여 넣을 때 클립보드를 읽습니다. 언제나 키를 누르거나 클릭한 뒤입니다. 다른 프로그램에 대신 붙여 넣는 일은 없습니다." },
  { title = "키보드를 엿보지 않음", text = "단축키는 시스템에 등록되어 있고, 시스템은 그 조합만 알려 줍니다. 다른 키는 전혀 알리지 않습니다." },
  { title = "관리자 권한 없음", text = "권한을 요구하지 않으며 스스로 권한을 높이지도 않습니다." },
  { title = "팩은 전부 유효하거나 전부 무효", text = "팩 파일은 읽기 전에 검사하며, 오류가 하나라도 있으면 거부합니다." },
]

[cta]
title = "사용자보다 먼저 찾아내세요"
text = "무료이며 계정도 사용 정보 수집도 없습니다. Windows, macOS, Linux용 팔레트와 명령줄."
+++
