use santiago::grammar::Grammar;
use santiago::lexer::LexerRules;
use std::fmt::Write;
use std::io::Write as IoWrite;
use svg_fmt::*;

enum PenState {
    Up,
    Down,
}

struct Logo {
    x: f32,
    y: f32,
    orientation: f32,
    pen_state: PenState,
}

impl Logo {
    fn draw(&mut self, ast: &AST) -> String {
        let mut svg: String = String::new();

        match ast {
            AST::Program(lexemes) => {
                for lexeme in lexemes {
                    let sub_svg = self.draw(lexeme);
                    svg.push_str(&sub_svg);
                }
            }
            AST::Command(lexemes) => {
                if lexemes.len() == 2 {
                    let order = &lexemes[0];
                    let number = &lexemes[1];

                    let value: i32;
                    if let AST::Number(v) = number {
                        value = *v;
                    } else {
                        value = 0;
                    }

                    let rad = self.orientation.to_radians();

                    match order {
                        AST::Forward => {
                            let next_x = self.x + (value as f32) * rad.cos();
                            let next_y = self.y + (value as f32) * rad.sin();

                            match self.pen_state {
                                PenState::Down => writeln!(
                                    &mut svg,
                                    "{}",
                                    line_segment(self.x, self.y, next_x, next_y)
                                )
                                .unwrap(),
                                PenState::Up => {}
                            }

                            self.x = next_x;
                            self.y = next_y;
                        }
                        AST::Backward => {
                            let next_x = self.x - (value as f32) * rad.cos();
                            let next_y = self.y - (value as f32) * rad.sin();

                            match self.pen_state {
                                PenState::Down => writeln!(
                                    &mut svg,
                                    "{}",
                                    line_segment(self.x, self.y, next_x, next_y)
                                )
                                .unwrap(),
                                PenState::Up => {}
                            }

                            self.x = next_x;
                            self.y = next_y;
                        }
                        AST::Left => {
                            self.orientation -= value as f32;
                        }
                        AST::Right => {
                            self.orientation += value as f32;
                        }
                        _ => {}
                    }
                } else if lexemes.len() == 1 {
                    match &lexemes[0] {
                        AST::PenUp => self.pen_state = PenState::Up,
                        AST::PenDown => self.pen_state = PenState::Down,
                        _ => {}
                    }
                } else if lexemes.len() == 3 {
                    let repeat_number: i32;

                    if let AST::Number(v) = &lexemes[1] {
                        repeat_number = *v;
                    } else {
                        repeat_number = 0;
                    }

                    for _ in 0..repeat_number {
                        svg.push_str(&self.draw(&lexemes[2]));
                    }
                }
            }
            AST::Empty => return svg,
            _ => {}
        }
        svg
    }

    fn compile(&mut self, ast: &AST) -> String {
        let mut svg: String = String::new();

        // Les valeurs de w et h sont arbitraires
        writeln!(&mut svg, "{}", BeginSvg { w: 400.0, h: 400.0 }).unwrap();

        let sub_svg: String = self.draw(ast);
        svg.push_str(&sub_svg);

        writeln!(&mut svg, "{}", EndSvg).unwrap();
        svg
    }
}

#[derive(Debug)]
enum AST {
    Program(Vec<AST>),
    Command(Vec<AST>),
    Repeat,
    Forward,
    Backward,
    Left,
    Right,
    PenUp,
    PenDown,
    Number(i32),
    Empty,
}

fn lexer_rules() -> LexerRules {
    santiago::lexer_rules!(
        "DEFAULT" | "FORWARD" = string "forward";
        "DEFAULT" | "BACKWARD" = string "backward";
        "DEFAULT" | "RIGHT" = string "right";
        "DEFAULT" | "LEFT" = string "left";
        "DEFAULT" | "PENUP" = string "penup";
        "DEFAULT" | "PENDOWN" = string "pendown";
        "DEFAULT" | "NUMBER" = pattern r"[0-9]+";
        "DEFAULT" | "REPEAT" = string "repeat";
        "DEFAULT" | "WS" = pattern r"\s" => |lexer| lexer.skip();
    )
}

fn grammar() -> Grammar<AST> {
    santiago::grammar!(
        "program" => rules "command" "program" => |lexemes| AST::Program(lexemes);
        "program" => empty => |_| AST::Empty;
        "command" => rules "order" "number" => |lexemes| AST::Command(lexemes);
        "command" => rules "state" => |lexemes| AST::Command(lexemes);
        "command" => rules "repeat" "number" "command" => |lexemes| AST::Command(lexemes);
        "repeat" => lexemes "REPEAT" => |_| AST::Repeat;
        "order" => lexemes "FORWARD" => |_| AST::Forward;
        "order" => lexemes "BACKWARD" => |_| AST::Backward;
        "order" => lexemes "RIGHT" => |_| AST::Right;
        "order" => lexemes "LEFT" => |_| AST::Left;
        "state" => lexemes "PENUP" => |_| AST::PenUp;
        "state" => lexemes "PENDOWN" => |_| AST::PenDown;
        "number" => lexemes "NUMBER" => |lexemes| {
            let value = str::parse::<i32>(&lexemes[0].raw).unwrap();
            AST::Number(value)
        };
    )
}

fn eval(ast: &AST) -> () {
    match ast {
        AST::Program(lexemes) => {
            for lexeme in lexemes {
                eval(lexeme);
            }
        }
        AST::Command(lexemes) => {
            if lexemes.len() == 2 {
                let order = &lexemes[0];
                let number: i32;

                if let AST::Number(v) = &lexemes[1] {
                    number = *v;
                } else {
                    number = 0;
                }

                match order {
                    AST::Forward => println!("Avance de {} unités", number),
                    AST::Backward => println!("Recule de {} unités", number),
                    AST::Left => println!("Tourne à gauche de {} degrés", number),
                    AST::Right => println!("Tourne à droite de {} degrés", number),
                    _ => {}
                }
            } else if lexemes.len() == 1 {
                match &lexemes[0] {
                    AST::PenUp => println!("Stylo levé"),
                    AST::PenDown => println!("Stylo baissé"),
                    _ => {}
                }
            } else if lexemes.len() == 3 {
                let repeat_number: i32;

                if let AST::Number(v) = &lexemes[1] {
                    repeat_number = *v;
                } else {
                    repeat_number = 0;
                }

                for _ in 0..repeat_number {
                    eval(&lexemes[2]);
                }
            }
        }
        AST::Empty => {
            println!("stop");
        }
        _ => {}
    }
}

fn main() {
    let input = "penup forward 100 pendown forward 100 right 90 forward 100 right 90 forward 100 right 90 forward 100 penup forward 100 pendown repeat 4 backward 100 right 90";

    let lexer_rules = lexer_rules();
    let lexemes = santiago::lexer::lex(&lexer_rules, &input).unwrap();
    println!("{:#?}", lexemes);

    let grammar = grammar();
    let parse_trees = &santiago::parser::parse(&grammar, &lexemes).expect("syntax error")[0];
    println!("{:#?}", parse_trees);

    println!("{:?}", parse_trees.as_abstract_syntax_tree());

    eval(&parse_trees.as_abstract_syntax_tree());

    let mut logo: Logo = Logo {
        x: 0.,
        y: 0.,
        orientation: 0.,
        pen_state: PenState::Up,
    };

    let svg = logo.compile(&parse_trees.as_abstract_syntax_tree());
    println!("{svg}");

    let mut file = std::fs::File::create("svg.svg").expect("Impossible d'ouvrir le fichier");

    writeln!(file, "{}", svg).expect("Erreur écriture fichier");
}
