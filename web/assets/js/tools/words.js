// The words of a tool, from the page (layouts/_partials/tools/words.html), in the page's
// language: a sentence by its key, or one with a number in the plural form the number takes.

export function wordsOf(tool) {
  const { plain, counted } = JSON.parse(tool.querySelector(".tool-words").textContent);
  const language = document.documentElement.lang;
  const plurals = new Intl.PluralRules(language);
  const numbers = new Intl.NumberFormat(language);
  const filled = (text, holes) =>
    text.replace(/\{(\w+)\}/g, (_, name) => numbers.format(holes[name]));
  return {
    number: (value) => numbers.format(value),
    say: (key, holes = {}) => filled(plain[key], holes),
    count: (key, n, holes = {}) => {
      const form = plurals.select(n);
      const said = counted[key].find((one) => plurals.select(one.of) === form);
      return filled(said.text, { n, ...holes });
    },
  };
}
