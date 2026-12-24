# Papfit design

Minimal and modern, with the colours and typefaces of Anthropic's public
[brand guidelines](https://github.com/anthropics/skills/tree/main/skills/brand-guidelines). Never use
Anthropic's or Claude's name or logo in the interface.

- **Colour:** warm paper and ink do almost all the work. Orange marks progress and nothing else: calories
  eaten, planned activities done, nights with enough sleep and the weight trend. Slate, the secondary
  colour, marks what can be tapped or is selected (filled buttons, switches, the open tab), and in
  Abitudini the days that are compared. Green marks what is done. Orange and green have too
  little contrast for small text, so text stays ink or muted.
- **Light and dark:** every colour has to work in both. The user can choose one under "Impostazioni", or
  follow the device.
- **Type:** Poppins for headings, numbers, controls and names. Lora for sentences that explain something.
  Only weights 400, 500 and 600. Sentence case everywhere, never tracked capitals.
- **Layout:** no cards. Sections are separated by space and one hairline. Everything aligns left. On a wide
  screen, `.columns` places a summary beside the details.
- **Navigation:** five tabs at most, so that they fit a phone. Impostazioni is the last one and holds what is
  rarely changed, reminders included. Never repeat a link to it on every page. A tab with several pages names
  them at the top (`Views`), and that name is the visible title. Pages below those have a `BackLink`.
- **Oggi** fits one phone screen without scrolling, 640 px high with the tabs. At the top, only for today, a small
  `Dashboard` motivates: the way to the goal weight and this week's counts. To add a number there, take one out.
  Below it are three sections and nothing else, Cibo, Attività and Sonno. They show in a line or two where the day stands, and each opens its own page under `/day`, where the logging happens.
- **One question per page:** Oggi and its pages are for logging, a Settimana page for looking ahead
  (in Pasti, today and tomorrow start open), Progressi for
  looking back. The weight is the only thing logged elsewhere, on its own page. Goals, plan settings and long
  histories have pages of their own. Aim for two phone screens at most, lists aside, and say each thing once. When there is something to decide on another page,
  a highlighted `LinkRow` says so.
- **One bold element per screen**, and everything around it stays quiet. On Oggi it is the weight lost.
- **Numbers before sentences:** put figures in `.stats` or beside a `Meter`, not in a paragraph. Explanations are
  short and come last, or wait in a closed `details`. Medical warnings and anything that loses data stay visible.
- **Controls:** at least 44 px high. One filled `.primary` button per form; everything else is `.quiet`.
  Searching a food is always open, because it is the quickest way to log an extra without knowing its calories.
  Usual extras are outlined buttons that wrap, because each one adds itself with a single tap. Forms that are
  not needed on every visit open from a button. Never move what was just tapped.
- **Errors:** a page loads and saves through `View`, or `Task` where that does not fit, and `Problem` shows what
  failed and tries it again. A form uses `Form` and shows what is wrong below itself.
- **Motion:** only in answer to a tap, under 250 ms, and off when the device asks for less motion.
- **Words:** name things as the user does, say what happened and what to do next. No filler.
- **Italian:** all visible text is Italian, written where it is used, and addresses the user as "tu". Avoid
  wording that depends on the user's gender. Numbers and dates go through `src/lib/format.ts`. Put a date
  after a colon, in brackets or after "in data", because "il" and "dal" change before 8 and 11. Fixed terms:
  piano pasti (meal plan), extra, alimento (a food to search), lista della spesa (shopping list), cambiare piatto (to swap a meal),
  alternative (dishes to swap with), pesata (weigh-in), tendenza (trend), obiettivo (goal), traguardo
  (milestone), promemoria (reminder), segnare (to log), attività (workout or training), notte (night,
  named by the day it ends on), soddisfazione (how good the sleep felt), piano attività (training plan),
  progressi (progress), report settimanale (weekly report), abitudini (patterns), revisione (AI review), dati di esempio (example data).

Colours and shared classes are in `src/app.css`. Use its variables, never a colour of your own.
