# Papfit design

Minimal and modern, with the colours and typefaces of Anthropic's public
[brand guidelines](https://github.com/anthropics/skills/tree/main/skills/brand-guidelines). Never use
Anthropic's or Claude's name or logo in the interface.

- **Colour:** warm paper and ink do almost all the work. Orange marks progress and nothing else: calories
  eaten, planned activities done, nights with enough sleep and the weight trend. Slate, the secondary
  colour, marks what can be tapped or is selected (filled buttons, switches, the open tab), and in charts
  what is outside the plan: extras and other activities. Green marks what is done. Orange and green have too
  little contrast for small text, so text stays ink or muted.
- **Light and dark:** every colour has to work in both. The user can choose one under "Impostazioni", or
  follow the device.
- **Type:** Poppins for headings, numbers, controls and names. Lora for sentences that explain something.
  Only weights 400, 500 and 600. Sentence case everywhere, never tracked capitals.
- **Layout:** no cards. Sections are separated by space and one hairline. Everything aligns left. On a wide
  screen, `.columns` places a summary beside the details.
- **Navigation:** five tabs at most, so that they fit a phone. Impostazioni is the last one and holds what is
  rarely changed, reminders included. Never repeat a link to it on every page.
- **One bold element per screen**, and everything around it stays quiet. On Today it is the day bar.
- **Controls:** at least 44 px high. One filled `.primary` button per form; everything else is `.quiet`.
  Usual extras are outlined buttons that wrap, because each one adds itself with a single tap.
- **Errors:** requests of a page go through `Task`, and `Problem` shows what failed and tries it again.
- **Motion:** only in answer to a tap, under 250 ms, and off when the device asks for less motion.
- **Words:** name things as the user does, say what happened and what to do next. No filler.
- **Italian:** all visible text is Italian, written where it is used, and addresses the user as "tu". Avoid
  wording that depends on the user's gender. Numbers and dates go through `src/lib/format.ts`. Put a date
  after a colon, in brackets or after "in data", because "il" and "dal" change before 8 and 11. Fixed terms:
  piano pasti (meal plan), extra, lista della spesa (shopping list), cambiare piatto (to swap a meal),
  alternative (dishes to swap with), pesata (weigh-in), tendenza (trend), obiettivo (goal), traguardo
  (milestone), promemoria (reminder), segnare (to log), attività (workout or training), notte (night,
  named by the day it ends on), soddisfazione (how good the sleep felt), piano attività (training plan),
  report settimanale (weekly report), abitudini (patterns), revisione (AI review), dati di esempio (example data).

Colours and shared classes are in `src/app.css`. Use its variables, never a colour of your own.
