fn password_game() -> eframe::Result<()>{
    let native_options = eframe::NativeOptions{
        viewport: eframe::egui::ViewportBuilder::default().with_maximized(true),
        ..Default::default()
    };
    eframe::run_native("PasswordApp", native_options, Box::new(|cc| Ok(Box::new(PasswordApp::new(cc)))))
        
}

enum GameProgress {
    PasswordEntrance(PasswordEntrance), //user types password
    GuessFellowship(GuessFellowship), //user can guess one time n(fellwoship)
    ShantPass, //failure
    ShallPass, //success
    Tournament(Tournament),
    GandalfExtra,
    NameGuessed
}


#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Player {
    Aragorn,
    Boromir,
    Legolas,
    Gimli,
    Gandalf,
    Sam,
    Frodo, 
    Pippin,
    Merry,
    #[default]
    Noone,
}

struct PasswordApp{
    future_progression: Option<GameProgress>,
    progress: GameProgress,
    question_ticker: usize,
    agreement: String,
    winner_total: Player,
    tournament: String,
    guessed_passwords: Vec< String>,
}


impl Player{
    fn name(self) -> &'static str {
        match self {
            Player::Aragorn => "Aragorn",
            Player::Boromir => "Boromir",
            Player::Legolas => "Legolas" ,
            Player::Gimli => "Gimli",
            Player::Gandalf => "Gandalf",
            Player::Sam => "Sam" ,
            Player::Frodo => "Frodo", 
            Player::Pippin => "Pippin",
            Player::Merry => "Merry",
            Player::Noone => "Noone", 
        }
    }
}

struct Question{
    upper:&'static str,
    lower:&'static str,
    upper_player: Player,
    lower_player: Player,
}


struct PasswordEntrance{
    second_chance: bool,
    small_entry_pw: String,
    big_entry_pw: String,
    user_password_guess: String,
    guess_counter: i32,
}

struct GuessFellowship{
    small_fellowship_str: String,
    big_fellowship_str: String,
    numeric_fellowship: i32,
    user_fellowship_guess: String,
}


struct Tournament{
    winner_01: Player,
    winner_23: Player, 
    winner_56: Player, 
    winner_78: Player, 
    winner_5678: Player, 
    winner_0123: Player,
    gandalf_counter:usize,
}



fn make_question(upper: &'static str, lower:&'static str, upper_player: Player,lower_player: Player) -> Question{
    Question{
    upper,
    lower,
    upper_player,
    lower_player,
    }
}



impl PasswordApp{
 fn new(_cc: &eframe::CreationContext<'_>) -> Self {
    Self{
        future_progression: None,
        progress: GameProgress::PasswordEntrance(PasswordEntrance {
            second_chance: true,
            small_entry_pw:"mellon".to_string(),
            big_entry_pw:"Mellon".to_string(),
            user_password_guess: String::new(),
            guess_counter:3,
        }),
        question_ticker: 0,
        agreement: String::new(),
        winner_total: Player::Noone,
        tournament: String::new(),
        guessed_passwords: Vec::new()
    }
}
    


    fn answer(
        state: &mut Tournament,
        question_ticker: &mut usize,
        future_progression: &mut Option<GameProgress>,
        agreement: &mut String,
        winner_total: &mut Player,
        selected_player: Player
        ) {
        *agreement = selected_player.name().to_string();
            match *question_ticker {
                0 => state.winner_23 = selected_player,
                1 => state.winner_01 = selected_player,
                2 => state.winner_56 = selected_player,
                3 => state.winner_78 = selected_player,
                4 => state.winner_0123 = selected_player,
                5 => state.winner_5678 = selected_player,
                6 => *winner_total = selected_player,
                7..=8 => {if selected_player == Player::Gandalf {
                            state.gandalf_counter+=1; 
                        }}
                9 => { if selected_player == Player::Gandalf {
                            state.gandalf_counter+=1; 
                        }
                        *future_progression = Some ( if state.gandalf_counter == 3 { 
                                GameProgress::GandalfExtra
                            } 
                            else {
                                GameProgress::NameGuessed
                            }); 
                    },
                _ => unreachable!("Out of range you are"),
            }
              *question_ticker+=1;
    }

 

 fn  match_my_quest (
        question_ticker: usize,
        state: &Tournament,
        ) -> Question{
        // A. LEGOLAS 2 VS. GIMLI 3
        let q_2_vs_3: Question = make_question(
            "Your eyesight is impressive! Probably because of your rather leafy diet?",
            "You're a great sprinter, but useless over long distances!",
            Player::Legolas,
            Player::Gimli);

        // B. ARAGORN 0  VS. BOROMIR 1
        let q_0_vs_1: Question = make_question(
            "No one is born to be king, right? Inheriting the throne is a burden, given your family's issues...",
            "You're a born leader! A true alpha: competent, charismatic, and clever!",
            Player::Aragorn,
            Player::Boromir);

        // C. SAM 5 VS FRODO 6
        let q_5_vs_6: Question = make_question(
            "You and your best friend are having a picnic. You brought the snacks and blankets.",
            "You didn't bring food, but brought your friend's crush. Wingman number one and all!",
            Player::Sam,
            Player::Frodo);

        // D. PIPPIN 7 VS MERRY 8
        let q_7_vs_8: Question = make_question(
            "DO NOT PUSH THE RED BUTTON!!! *pushes*",
            "Let's make an identical copy of the red button and put it right next to the original! *cackles*",
            Player::Merry,
            Player::Pippin);

        // E.  WINNER OF ARAGORN/BOROMIR 01 VS. WINNER OF LEGOLAS/GIMLI 23
        let q_01_vs_23: Question = make_question(
            "You care about men and their politics. Like, a lot.",
            "Honestly, men are fine, but there are so many other, more interesting people out there.",
            state.winner_01,
            state.winner_23);

        // F. WINNER OF SAM/FRODO 56 VS. WINNER OF PIPPIN/MERRY 78
        let q_56_vs_78: Question = make_question(
            "Being invited to the council is an honor, and my duty is a burden I take on with a heavy heart.",
            "Lol, I kind of snuck into it, but I'll help my bro out anytime. So, I'm down! Where are we going?",
            state.winner_56,
            state.winner_78);

        // G. WINNER OF ARAGORN/BOROMIR/LEGOLAS/GIMLI 56 VS. WINNER OF SAM/FRODO/PIPPIN/MERRY
        let q_0123_vs_5678:Question = make_question(
            "Travel, trade, culture, politics! The world is vast, the people different - that is my place. ",
            "Yes, I enjoy a good hike, but home is where my heart is. And my food. And my books. And my friends.",
            state.winner_0123,
            state.winner_5678);
         // H GANDALF VS  LEGOLAS AND GIMLI   
         let q_g_vs_23_0: Question  = make_question(
            "You have all the time in the world. Would you spend it smoking weed and relaxing?",
            "Or would you travel with your friend and explore new cultures? Maybe enter a drinking contest somewhere?", 
            Player::Gandalf,
            state.winner_23);


        // I. GANDALF VS. TEAM ARAGORN 0 AND BOROMIR 1
        let q_g_vs_01: Question = make_question(
            "In your sleep, you always have your eyes open!",
            "In your sleep, you see a strange tree...",
            Player::Gandalf,
            state.winner_01);

        // J. GANDALF VS. TEAM PIPPIN 7 AND MERRY 8
        let q_g_vs_78: Question = make_question(
            "Horrible crisis averted (unexpected visitors, the fall of mankind)! You find the guy \"in charge\" and smack him into competence!",
            "Eh, you helped! Now's not the time for action, now's the time for celebration. Time for a feast!",
            Player::Gandalf,
            state.winner_78);


        let current_question: Question = match question_ticker{
            0 => q_2_vs_3,
            1 => q_0_vs_1,
            2 => q_5_vs_6,
            3 => q_7_vs_8,
            4 => q_01_vs_23,
            5 => q_56_vs_78,
            6 => q_0123_vs_5678,
            7 => q_g_vs_23_0, //Gandalf
            8 => q_g_vs_01, //Gandalf
            9 => q_g_vs_78, // Gandalf
           // 10 => {}, //ExtraGandalf
            _ => unreachable!("Out of range you are"), 
        };
    return current_question;
    }
}



impl eframe::App for PasswordApp{
    fn ui( &mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            eframe::egui::Color32::from_rgb(38, 65, 50)
        );
        ui.ctx().set_zoom_factor(1.75);
        
        match &mut self.progress {

        GameProgress::PasswordEntrance(state) => {
            ui.heading("*** Gandalf and the gang infront of Moria ***");    
            let check = if state.guess_counter < 2 {"try" } else {"tries"};
                ui.horizontal(|ui| {
                    ui.label(format!("Speak friend and enter! Thou has {} {}! :",state.guess_counter, check));
                    ui.add(eframe::egui::TextEdit::singleline(&mut state.user_password_guess));
                    if ui.button("Cast it into the checker!").clicked() && !state.user_password_guess.trim().is_empty(){
                        self.guessed_passwords.push(state.user_password_guess.clone());
                        if state.user_password_guess == state.small_entry_pw || state.user_password_guess == state.big_entry_pw {
                           self.future_progression = Some(GameProgress::ShallPass);
                        }
                        else {
                            state.guess_counter-=1;
                            if state.guess_counter <=0 {
                               self.future_progression = Some ( if state.second_chance {
                                                                GameProgress::GuessFellowship(GuessFellowship {
                                                                    small_fellowship_str: "nine".to_string(),
                                                                    big_fellowship_str:"Nine".to_string(),
                                                                    numeric_fellowship:9,
                                                                    user_fellowship_guess: String::new(),
                                                                })
                                                            }
                                                            else
                                                                {
                                                                    GameProgress::ShantPass
                                                                }
                                                            );
                            }
                        }
                    }
                });

                for password in &self.guessed_passwords {
                    ui.label(password);
                }

                if ui.button("Unburden yourself from your shameful past (clear list)").clicked() {
                    self.guessed_passwords.clear();
                }
            } //GameProgress::PasswordEntrance


        GameProgress::GuessFellowship(state) => {
                    ui.painter().rect_filled(
                        ui.max_rect(),
                        0.0,
                        eframe::egui::Color32::from_rgb(50, 15, 51)
                    );
                    ui.heading("*** Gandalf and the gang panicking infront of Moria ***");
                    ui.label("You foolish son of a Took! The monster is coming!");
                    ui.horizontal(|ui| {
                        ui.label("Quick, how many were there in the fellowship?");
                        ui.add(eframe::egui::TextEdit::singleline(&mut state.user_fellowship_guess));
                        });
                    let guess = state.user_fellowship_guess.trim();
                    let guessed_correctly = guess == state.small_fellowship_str 
                            || guess == state.big_fellowship_str
                            || guess.parse::<i32>().ok() == Some(state.numeric_fellowship);

                        if ui.button("Have courage and check!").clicked() && !guess.is_empty(){
                            self.future_progression = Some( if guessed_correctly {
                                        GameProgress::PasswordEntrance(PasswordEntrance {
                                            second_chance:false,
                                            small_entry_pw:"mellon".to_string(),
                                            big_entry_pw:"Mellon".to_string(),
                                            user_password_guess: String::new(),
                                            guess_counter:state.numeric_fellowship,
                                        }) 
                                    }
                                    else {
                                        GameProgress::ShantPass
                                    }
                                );    
                        }
                    }  // closes GameProgress::GuessFellowship

                    

        GameProgress::ShantPass => {
            ui.painter().rect_filled(
                ui.max_rect(),
                0.0,
                eframe::egui::Color32::from_rgb(80,1, 1)
            );
            ui.heading("*** Gandalf and the gang eaten infront of Moria ***");
            ui.label(" ********************************************************************");
            ui.label("************************ YOU SHALL NOT PASS ************************");
            ui.label(" ********************************************************************");
        } 

        GameProgress::ShallPass => {
            ui.painter().rect_filled(
                ui.max_rect(),
                0.0,
                eframe::egui::Color32::from_rgb(255, 182, 193)
            );

            ui.heading("*** Gandalf and the gang safe inside the halls of Moria ***");
            ui.label(" ***************************************************************************");
            ui.label(" ***************************************************************************");
            ui.label("Welcome to Middle Earth my friend! Does thy want to continue in thyne quest?");
            ui.label(" ***************************************************************************");
            ui.label(" ***************************************************************************");
            if ui.button("Yes").clicked()
                {
                   self.future_progression = Some(GameProgress::Tournament(Tournament{
                        winner_01: Player::Noone,
                        winner_23: Player::Noone, 
                        winner_56: Player::Noone, 
                        winner_78: Player::Noone,
                        winner_0123: Player::Noone, 
                        winner_5678: Player::Noone,
                        gandalf_counter: 0,
                    }));
                }
            if ui.button("No").clicked() {
                    std::process::exit(0);             
            }
        } // closes GameProgress::ShallPass
            

        GameProgress::Tournament(state) => {
            ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            eframe::egui::Color32::from_rgb(1, 15, 51)
            );
            ui.heading("*** Welcome to Middle Earth! And now who might you be? ***");
            ui.label("*********************************************************************");
            ui.label(format!("************************* ~~~ QUESTION {} ~~~ ************************", self.question_ticker));
            ui.label("*********************************************************************");
            ui.label(format!("****    ****    ****    **** {} ****    ****    ****    ****", self.tournament));
             match self.question_ticker{
                    0..=3 => self.tournament = "QUARTERFINALS ".to_string(),
                    4..=5 => self.tournament = "SEMIFINALS ".to_string(),
                    6 => self.tournament = "FINALS ".to_string(),
                    7..=9 => self.tournament = "GANDALF VS WINNERS".to_string(),
                    _ => self.tournament = " ".to_string()
                }
            let current_question  = Self::match_my_quest(self.question_ticker, state);

            if !self.agreement.is_empty()
                { ui.label(format!("  {} agrees with you.",self.agreement));
            }

            if ui.button(current_question.upper).clicked() {
                let selected_player = current_question.upper_player;
                
            Self::answer(state, &mut self.question_ticker, &mut self.future_progression, 
                &mut self.agreement, &mut self.winner_total, selected_player);
            }

            if ui.button(current_question.lower).clicked() {
                let selected_player = current_question.lower_player;
                
            Self::answer(state, &mut self.question_ticker, &mut self.future_progression, 
                &mut self.agreement, &mut self.winner_total, selected_player);
                    
            }
        } // closes GameProgress::Tournament


    
        GameProgress::GandalfExtra => {
            ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            eframe::egui::Color32::from_rgb(175, 238, 230)
            );
            // K. OPTIONAL: IF GANDALF WINS A, B, AND C
        // GANDALF VS. THE WINNER OF ALL THE OTHER MATCHES
            ui.heading("*** Secret wizard battle found ***");
            ui.label("*********************************************************************");
            ui.label(format!("************************* ~~~ QUESTION 10 ~~~ ************************"));
            ui.label("*********************************************************************");
            ui.label(format!("****    ****    ****    **** EXTRA SPECIAL BONUS ROUND ****    ****    ****    ****"));
        let current_question: Question = make_question(
            "You're a mix between a lone wolf(*howls*) and a free spririted hippie!",
            "You're more of a team player, working best with your best mate(s).",
            Player::Gandalf,
            self.winner_total);
            ui.label(format!("  {} agrees with you.", self.agreement));
            if ui.button(current_question.upper.to_string()).clicked(){
                let selected_player = current_question.upper_player;
                self.agreement=selected_player.name().to_string();
                self.winner_total = selected_player;
                self.future_progression = Some(GameProgress::NameGuessed);
            }

            if ui.button(current_question.lower).clicked() {
                    self.agreement = self.winner_total.name().to_string();
                    self.future_progression = Some(GameProgress::NameGuessed);
            } 
        } // GameProgress::GandalfExtra

        GameProgress::NameGuessed => {
            ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            eframe::egui::Color32::from_rgb(120, 80, 0)
            );
            ui.heading("********************* WINNER OF NAMES FOUND  **********************");
            ui.label(format!("  {} agrees with you.", self.agreement));
            ui.label("*********************************************************************");
            ui.label("*********************************************************************");
            ui.label(format!("Ahhh now I see you clearly, the palantir is no longer fogged! You are {}!", self.winner_total.name().to_string()));
            ui.label("*********************************************************************");
            ui.label("*********************************************************************");
            ui.horizontal(|ui| {
                ui.label("Did I choose wrong? Do you want to open the book again? ");
                if ui.button("Restart").clicked(){
                    self.agreement = Player::Noone.name().to_string();
                    self.question_ticker = 0;
                    self.winner_total = Player::Noone;
                    self.future_progression = Some(GameProgress::Tournament(Tournament{   // can we make player tyoe defautl do noon eso we dont need to initiate again?
                        winner_01 : Player::Noone,
                        winner_23 : Player::Noone, 
                        winner_56 : Player::Noone, 
                        winner_78 : Player::Noone, 
                        winner_5678 : Player::Noone, 
                        winner_0123 : Player::Noone,
                        gandalf_counter: 0
                    }));
                }
            });
        }  //closes GameProgress::NameGuessed

    } //closes match states
    if let Some(next) = self.future_progression.take() {
    self.progress = next;
}

    if ui.button("I shall leave immeadiatly").clicked(){
            std::process::exit(1);
    }
    
    } //closes fn ui        
} // closes App eframe

fn main() -> eframe::Result<()>{
    return password_game();   
}