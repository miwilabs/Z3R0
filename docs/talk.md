# Tell Z3R0

[Open the playground](https://z3r0.miwilabs.ch/#talk). Type **Count down
from five to one and say Go!** and press **Write code**. Look at the code
and the result side by side.

```text
number = 5
while number >= 1 do
  print number
  number = number - 1
end
print "Go!"
```

Now ask **Start at three instead.** The first line changes to `number = 3`.
The program prints 3, 2, 1 and Go! Try editing the first line yourself
and press **Run**. **Undo** goes back to the previous draft after a
request. **Save .z0** downloads the script. Save before you leave the page.

## Ideas to try

| Ask | What to look for |
| --- | --- |
| Say Hello three times | A loop that repeats one line |
| Draw a triangle with 4 rows | A picture made of stars |
| How much are 3 scoops at 1.25 each? | A total of 3.75 |
| Show me even numbers from 1 to 8 | 2, 4, 6, 8 |
| Set score to 3. Add seven to score. If score is at least ten then say Winner otherwise say Try again. | A decision you can change by editing the score |
| Make a function called double that doubles a number. Show double of 1.25. | A reusable function that gives you 2.5 |

Try **Make it five times instead** after the greeting or **Then say
Goodbye!** to add a line. A new idea can replace the draft. Follow-ups
use the code in the editor, including your changes. Each lesson has a
separate draft. Use **Reset** to start fresh.

## What works locally

The built-in writer recognizes common English requests and some German,
such as “Zähle von fünf bis eins und sage Los!” It works best with short
steps and concrete numbers. It can misunderstand a request. Check the
result and try one step at a time. It cannot create arbitrary apps or
access your files from the playground.

The playground loads the writer when you open **Tell Z3R0**. It checks
the proposed script with the same limited preview used by the lessons.
If generation or preview fails, your code stays in the editor. Requests
are limited to 1,024 UTF-8 bytes and scripts to 4,096 bytes. The preview
also limits work and output.

The microphone appears only when the browser reports that
[local dictation](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/processLocally)
is ready for the selected language. Press it to dictate, check the words,
then choose **Write code**. If the browser already has a compatible
[on-device model](https://developer.chrome.com/docs/ai/prompt-api), you
can opt in to using it for requests the built-in writer cannot recognize.
This option starts off. The writer never requests model downloads or sends
your request to a remote generation service. Review generated code before
compiling it or running it outside the playground.

## Offline command line

From the repository root in PowerShell with Rust installed, run

```powershell
cargo build --release --example z0talk --locked --offline
.\target\release\examples\z0talk.exe --out launch.z0 "Count down from five to one and say Go!"
.\target\release\examples\z0talk.exe --edit launch.z0 --out shorter.z0 "Start at three instead"
```

Leave out `--out` to print source to the terminal. The tool checks the
script with the preview and bootstrap compiler. It refuses to overwrite
a file and never runs a native program. The compiler and generated
executables have no dependency on the writer.

To test the writer and build its separate browser module with the
`wasm32-unknown-unknown` Rust target installed, run

```powershell
cargo test --test conversation --locked --offline
cargo build --release --example conversation --target wasm32-unknown-unknown --locked --offline
```
