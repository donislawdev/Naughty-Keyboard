---
title: 텍스트 입력란 테스트케이스
url: /ko/guides/test-cases-for-a-text-field/
seoTitle: 텍스트 입력란 테스트케이스 예시 - 실제 값과 함께
description: 텍스트 입력란 테스트케이스 예시를 값과 함께 정리했습니다. 빈 값과 보이지 않는 문자, 길이 경계값, 유니코드, 숫자, 날짜, 내보내기에서 깨지는 값까지 다룹니다.
lead: 텍스트 입력란은 폼이 염두에 둔 값만이 아니라 실제로 들어올 값으로 테스트합니다. 여기 그 경우들이 있습니다. 각각 실제 값과 그 값이 자주 망가뜨리는 것을 함께 적었습니다.
source: "aa22de773741"
---

## 텍스트 입력란은 무엇으로 테스트하나요?

폼이 염두에 둔 이름 말고도 사용자와 데이터가 실제로 넣는 것으로 합니다. 아무것도 없는 값, 아무도 보지 못하는 공백, 길이 제한과 정확히 같거나 조금 넘는 값, ASCII 밖의 글자, 다른 방식으로 쓴 숫자와 날짜, 파서가 다른 뜻으로 읽는 단어, 내보낼 때만 문제가 되는 문자입니다. 아래에서 하나씩 다룹니다. 모든 값은 [카탈로그](/packs/)에서 가져왔으며 무엇을 자주 망가뜨리는지 적혀 있고, 올바른 앱은 어떻게 하는지로 이어집니다.

## 값을 넣은 뒤 무엇을 확인하나요?

매번 같은 다섯 가지입니다.

1. **입력한 그대로 저장되었나요?** 레코드를 다시 열어 비교하세요.
2. **브라우저와 서버의 판단이 같나요?** 폼은 받아들이고 서버는 거부하는 값, 또는 그 반대는 가장 자주 발견되는 결함입니다.
3. **메시지가 문제를 알려 주나요?** 한 글자 긴 값에 “잘못된 입력”이라고만 나오면 그 자체가 결함입니다.
4. **전체 과정을 견디나요?** 검색하고, 수정하고, 목록에서 보세요.
5. **내보내기를 견디나요?** 앱이 만든 CSV나 스프레드시트를 열어 보세요.

## 빈 값, 공백, 보이지 않는 문자

빈 값과 채워진 값의 경계를 테스트하세요. 한쪽에서는 공백을 잘라 내고 다른 쪽에서는 그대로 두면, 한 계층에는 비어 있고 다음 계층에는 채워진 값이 생깁니다.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

이미 가지고 있는 텍스트에 이런 문자가 숨어 있는지 보려면 [보이지 않는 문자 찾기](/tools/hidden-characters/)에 붙여 넣으세요.

## 길이와 제한

제한보다 하나 적게, 정확히 제한만큼, 하나 많게 테스트한 다음 훨씬 긴 값도 넣어 보세요. 제한이 문자를 세는지 바이트를 세는지도 확인하세요. UTF-8에서 ASCII 밖의 글자는 한 문자이지만 2바이트 이상입니다. [정확한 길이의 텍스트](/character-limit-test-text/)에 복사해서 쓸 텍스트가 있습니다.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## ASCII 밖의 글자와 유니코드

사용자들의 이름에 실제로 들어 있는 글자와, 텍스트를 세고 비교하고 그리는 방식을 바꾸는 문자를 테스트하세요.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## 파서가 다른 뜻으로 읽는 단어

입력란과 데이터베이스 사이의 어떤 프로그램에는 “값 없음”, “거짓”, “숫자가 아님”을 뜻하는 단어를 테스트하세요.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## 숫자

입력란이 받는 가장 작은 값과 가장 큰 값, 그 바로 바깥의 수, 숫자 자료형의 양 끝, 아무도 예상하지 않은 곳의 음수, 다른 나라 방식으로 쓴 숫자를 테스트하세요. 직접 만든 입력란의 범위에 맞는 값은 [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers)가 만들어 줍니다.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## 날짜

입력란이 받는 첫날과 마지막 날, 그 바로 바깥의 날, 존재하지 않는 날짜, 두 가지로 읽히는 날짜, 보통 범위를 벗어난 연도를 테스트하세요. 직접 만든 입력란의 범위에 맞는 값은 [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates)가 만들어 줍니다.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## 내보낼 때만 깨지는 값

폼 다음에 일어나는 일을 테스트하세요. 유효성 검사를 통과한 값도 앱이 내보내는 파일과, 그 파일을 여는 사람의 스프레드시트를 망가뜨릴 수 있습니다.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## 파일 이름

입력란의 값이 파일 이름이 된다면, 파일 시스템이 거부하거나 다르게 읽는 이름으로 테스트하세요.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## 전부 빠르게 훑으려면?

팔레트를 쓰면 값마다 단축키 한 번입니다. 입력란을 클릭하고 {{< kbd "Alt+Shift+N" >}}을 누르고 결과를 본 뒤, 다음 값을 위해 다시 누르세요. 값이 무언가를 망가뜨리면 {{< kbd "Alt+Shift+B" >}}가 이슈에 붙여 넣을 보고서를 복사합니다. [시작하기](/docs/getting-started/)는 2분 정도 걸립니다.

자동화 테스트에는 `nkb emit`이 어떤 팩이든 JSON, CSV 또는 한 줄에 값 하나씩 출력합니다.

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

카탈로그에는 값 {{< count "value" >}}개와 팩 {{< count "pack" >}}개가 있으며, [팩 페이지](/packs/)에서 모두 볼 수 있습니다.
