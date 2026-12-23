# Papfit design

Minimal and modern, with the colours and typefaces of Anthropic's public
[brand guidelines](https://github.com/anthropics/skills/tree/main/skills/brand-guidelines). Never use
Anthropic's or Claude's name or logo in the interface.

- **Colour:** warm paper and ink do almost all the work. Orange marks progress and nothing else: calories
  eaten and the weight trend. Blue marks extras. Green marks what is done. None of the three has enough
  contrast for small text, so text stays ink or muted.
- **Type:** Poppins for headings, numbers, controls and names. Lora for sentences that explain something.
  Only weights 400, 500 and 600. Sentence case everywhere, never tracked capitals.
- **Layout:** no cards. Sections are separated by space and one hairline. Everything aligns left. On a wide
  screen, `.columns` places a summary beside the details.
- **One bold element per screen**, and everything around it stays quiet. On Today it is the day bar.
- **Controls:** at least 44 px high. One filled `.primary` button per form; everything else is `.quiet`.
- **Errors:** requests of a page go through `Task`, and `Problem` shows what failed and tries it again.
- **Motion:** only in answer to a tap, under 250 ms, and off when the device asks for less motion.
- **Words:** name things as the user does, say what happened and what to do next. No filler.

Colours and shared classes are in `src/app.css`. Use its variables, never a colour of your own.
