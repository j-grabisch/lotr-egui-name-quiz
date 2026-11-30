# lotr-egui-name-quiz
Speak, friend! Guess the password, “Mellon,” to enter, then take a personality quiz to find out which member of the Fellowship you are.  
Built with Rust, eframe, and egui.

## run the game 

Install Rust, clone or download this repository, then:
cd lotr-eqgui-name-quiz
cargo run

## how to play

1. guess the password "Mellon" or "mellon"
![Screenshot of password guess](guess_password.png)

2. if you guessed wrong, type in "9", "Nine" or "nine" to add the number of tries to the password guesses
![Screenshot of guess fellowship number ](guess_fellowship_number.png)

3. if you failed - leave and start the program again
![Screenshot of failure ](failed_guessing.png)

4. if you succeed, you can move to the personality quiz
![Screenshot of success ](correctly_guessed_password.png)

4. you can choose between two characters each round which is  build like quarterfinals
![Screenshot of success ](personality_quiz.png)

6. if you guessed pro Gandalf 3 times, you get a special round
![Screenshot of extra Gandalf round ](secret_gandalf_round.png)

7. if you are unhappy with your character, retry
![Screenshot of the name chosen for you ](name_found.png)
