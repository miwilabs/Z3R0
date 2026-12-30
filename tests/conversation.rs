#[path = "../playground/preview.rs"]
mod playground;
#[path = "../talk/mod.rs"]
mod talk;

fn generate(prompt: &str, current: &str, expected: &str) -> String {
    let src = talk::write(prompt, current).unwrap_or_else(|e| panic!("{prompt}: {e}"));
    assert_eq!(
        playground::preview(&src).unwrap(),
        expected,
        "{prompt}\n{src}"
    );
    z3r0::compile_z0_sys_to_pe64(&src).unwrap();
    src
}

#[test]
fn requests_produce_editable_scripts() {
    for (prompt, expected) in [
        ("Can you write a program that counts down from five to one and says Go!?", "5\n4\n3\n2\n1\nGo!\n"),
        ("Please say “Hello, Mia!” twice", "Hello, Mia!\nHello, Mia!\n"),
        ("Show me even numbers from 1 to 8","2\n4\n6\n8\n"),
        ("Count from 2 to 9 by 3","2\n5\n8\n"),
        ("Show the seven times table","7\n14\n21\n28\n35\n42\n49\n56\n63\n70\n"),
        ("What is 3.5 times two plus 4?", "11\n"),
        ("What is 2 plus 3 times 4?", "14\n"),
        ("Divide seven by two", "3.5\n"),
        ("How much are 3 scoops at 1.25 each?", "3.75\n"),
        ("I have 3 apples and I get 2 more. How many do I have?", "5\n"),
        ("Set score to 3. Add seven to score. If score is at least ten then say Winner otherwise say Try again.", "Winner\n"),
        ("Set score to 0. Repeat 3 times add 2 to score. Show score.", "6\n"),
        ("Set score to 0. If score is above 5 say Win else say Try again", "Try again\n"),
        ("Make a function called triple that multiplies a number by 3 and show triple of 7.", "21\n"),
        ("Make a function called double that doubles a number. Show double of 1.25.", "2.5\n"),
        ("Draw a triangle with 4 rows", "*\n**\n***\n****\n"),
        ("Make a square of 3 stars", "***\n***\n***\n"),
        ("Show the first 7 Fibonacci numbers", "0\n1\n1\n2\n3\n5\n8\n"),
        ("Sum the numbers from 1 to 10", "55\n"),
        ("Zähle von fünf bis eins und sage Los!", "5\n4\n3\n2\n1\nLos!\n"),
        ("Zeige die geraden Zahlen von 1 bis 8", "2\n4\n6\n8\n"),
        ("Was ist 1,25 mal 3?", "3.75\n"),
        ("Setze Punkte auf 4. Wenn Punkte größer als 3 sind, sage toll, sonst sage schade.", "toll\n"),
        ("Sag Hallo dreimal", "Hallo\nHallo\nHallo\n"),
        ("Say \"if 4 then print 8 end\" twice","if 4 then print 8 end\nif 4 then print 8 end\n"),
        ("Say \"Grüezi 🌍\"","Grüezi 🌍\n"),
        ("Say \"1 = 1\"","1 = 1\n"),
    ] {
        generate(prompt,"",expected);
    }
}

#[test]
fn followups_respect_the_current_source() {
    let draft = generate("Say Hi twice", "", "Hi\nHi\n");
    let draft = generate("Make it three times instead", &draft, "Hi\nHi\nHi\n");
    let draft = generate("Make it say Hello instead", &draft, "Hello\nHello\nHello\n");
    let draft = generate(
        "Then say Goodbye!",
        &draft,
        "Hello\nHello\nHello\nGoodbye!\n",
    );
    generate("Change 3 to 1", &draft, "Hello\nGoodbye!\n");
    let count = generate(
        "Count down from 4 to 1 and say Go!",
        "",
        "4\n3\n2\n1\nGo!\n",
    );
    generate("Now start at 2 instead", &count, "2\n1\nGo!\n");
    generate(
        "Change 3 to 2",
        "// 3\nprint \"3\"\nprint 3\nprint 13",
        "3\n2\n13\n",
    );
    generate(
        "Change \"Hi\" to \"Hi again\"",
        "print \"Hi\"",
        "Hi again\n",
    );
    assert!(talk::write("Change 3 to 2", "print 3\nprint 3").is_err());
    assert!(talk::write("Change 3 to 2", "print \"3\"").is_err());
}

#[test]
fn check_before_accepting_any_draft() {
    for prompt in [
        "",
        "Create a flying castle",
        "Send an email",
        "Count from 1 to 20000",
        "Count to 10 by 0",
        "Write a program that opens a file",
        "print load64(0)",
        "win_exit(1)",
        "fn main() -> i64 {return 3;}",
        "Say \"oops",
        "repeat 4.5 times say Hi",
        "repeat 999 times say \"Too much output\"",
        "What is 3 divided by zero?",
        "Set score to load64(123)",
        "Change 9 to 1",
        &"x".repeat(1025),
        "Say Hi\0now",
    ] {
        if let Ok(src) = talk::write(prompt, "") {
            assert!(playground::preview(&src).is_err(), "{prompt} => {src}");
        }
    }
    let p = generate("Say \"win_exit(1)\"", "", "win_exit(1)\n");
    assert_eq!(p, "print \"win_exit(1)\"");
}

#[test]
fn no_runtime_layer() {
    let code = generate("Say Hello three times", "", "Hello\nHello\nHello\n");
    let ordinary = "repeat 3 times\n  print \"Hello\"\nend";
    assert_eq!(code, ordinary);
    assert_eq!(
        z3r0::compile_z0_sys_to_pe64(&code).unwrap(),
        z3r0::compile_z0_sys_to_pe64(ordinary).unwrap()
    );
}
