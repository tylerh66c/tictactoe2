/*
By: <tyler>
Date: 2025-11-04
Program Details: <singleplayer tic tac toe>
*/

mod modules;
use crate::miniquad::date;
use crate::modules::label::Label;
use crate::modules::text_button::TextButton;
use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "Tic Tac Toe".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}


#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(date::now() as u64);
    let btn_reset = TextButton::new(50.0, 500.0, 200.0, 65.0, "Restart", DARKGRAY, GRAY, 35);
    let btn_exit = TextButton::new(702.0, 0.0, 200.0, 65.0, "Exit", DARKGRAY, GRAY, 35);
    let btn_topleft = TextButton::new(300.0, 200.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_topmid = TextButton::new(400.0, 200.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_topright = TextButton::new(500.0, 200.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_midleft = TextButton::new(300.0, 300.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_middle = TextButton::new(400.0, 300.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_midright = TextButton::new(500.0, 300.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_btmleft = TextButton::new(300.0, 400.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_btmmid = TextButton::new(400.0, 400.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let btn_btmright = TextButton::new(500.0, 400.0, 80.0, 80.0, "", BLACK, DARKGRAY, 50);
    let mut lbl_winner = Label::new("", 50.0, 100.0, 50);
    let lbl_xwin: Label = Label::new("X Wins:", 700.0, 100.0, 30);
    let mut lbl_xcount: Label = Label::new("0", 800.0, 100.0, 30);
    let lbl_owin = Label::new("O Wins:", 700.0, 130.0, 30);
    let mut lbl_ocount = Label::new("0", 800.0, 130.0, 30);
    let mut btns: [TextButton; 9] = [
        btn_topleft,
        btn_topmid,
        btn_topright,
        btn_midleft,
        btn_middle,
        btn_midright,
        btn_btmleft,
        btn_btmmid,
        btn_btmright,
    ];
    loop {
        (clear_background(WHITE));

        if btn_exit.click() {
            break;
        }
        if btn_reset.click() {
            for btn in &mut btns {
                btn.set_text("");
                btn.enabled = true;
                lbl_winner.set_text("");
            }
        }

        for btn in &mut btns {
            if btn.click() {
                btn.set_text("X");
                btn.enabled = false;
                let mut play = true;
                
                if btns[0].get_text() == "X" && btns[1].get_text() == "X" && btns[2].enabled == true || btns[4].get_text() == "X" && btns[6].get_text() == "X" && btns[2].enabled == true {
                    btns[2].set_text("O");
                    btns[2].enabled = false;
                } else if btns[3].get_text() == "X" && btns[4].get_text() == "X" && btns[5].enabled == true || btns[2].get_text() == "X" && btns[8].get_text() == "X" && btns[5].enabled == true {
                    btns[5].set_text("O");
                    btns[5].enabled = false;
                } else if btns[6].get_text() == "X" && btns[7].get_text() == "X" && btns[8].enabled == true || btns[0].get_text() == "X" && btns[4].get_text() == "X" && btns[8].enabled == true {
                    btns[8].set_text("O");
                    btns[8].enabled = false;
                } else if btns[2].get_text() == "X" && btns[5].get_text() == "X" && btns[8].enabled == true || btns[6].get_text() == "X" && btns[7].get_text() == "X" && btns[8].enabled == true|| btns[0].get_text() == "X" && btns[4].get_text() == "X" && btns[8].enabled == true{
                    btns[8].set_text("O");
                    btns[8].enabled = false;
                } else if btns[2].get_text() == "X" && btns[1].get_text() == "X" && btns[0].enabled == true || btns[8].get_text() == "X" && btns[4].get_text() == "X" && btns[0].enabled == true || btns[6].get_text() == "X" && btns[3].get_text() == "X" && btns[0].enabled == true{
                    btns[0].set_text("O");
                    btns[0].enabled = false;
                } else if btns[0].get_text() == "X" && btns[8].get_text() == "X" && btns[4].enabled == true || btns[1].get_text() == "X" && btns[7].get_text() == "X" && btns[4].enabled == true || btns[3].get_text() == "X" && btns[5].get_text() == "X" && btns[4].enabled == true || btns[6].get_text() == "X" && btns[2].get_text() == "X" && btns[4].enabled == true{
                    btns[4].set_text("O");
                    btns[4].enabled = false;
                } else if btns[2].get_text() == "X" && btns[4].get_text() == "X" && btns[6].enabled == true || btns[8].get_text() == "X" && btns[7].get_text() == "X" && btns[6].enabled == true || btns[0].get_text() == "X" && btns[3].get_text() == "X" && btns[6].enabled == true {
                    btns[6].set_text("O");
                    btns[6].enabled = false;
                } else if btns[4].get_text() == "X" && btns[7].get_text() == "X" && btns[1].enabled == true || btns[0].get_text() == "X" && btns[2].get_text() == "X" && btns[1].enabled == true {
                    btns[1].set_text("O");
                    btns[1].enabled = false;
                } else if btns[1].get_text() == "X" && btns[4].get_text() == "X" && btns[7].enabled == true || btns[6].get_text() == "X" && btns[8].get_text() == "X" && btns[7].enabled == true {
                    btns[7].set_text("O");
                    btns[7].enabled = false;
                } else if btns[5].get_text() == "X" && btns[4].get_text() == "X" && btns[3].enabled == true || btns[0].get_text() == "X" && btns[6].get_text() == "X" && btns[3].enabled == true {
                    btns[3].set_text("O");
                    btns[3].enabled = false;
                } else {
                    while play {
                        if btns.iter().all(|btn| btn.enabled == false) {
                            break;
                        }
                        let random_btn = rand::gen_range(0, 8);
                        if btns[random_btn].enabled == true {
                            btns[random_btn].set_text("O");
                            btns[random_btn].enabled = false;
                            play = false;
                        }
                    }
                }
                if btns[0].get_text() == "X" && btns[1].get_text() == "X" && btns[2].get_text() == "X"
                    || btns[2].get_text() == "X" && btns[5].get_text() == "X" && btns[8].get_text() == "X"
                {
                    lbl_winner.set_text("X wins!");
                    lbl_xcount.set_text((lbl_xcount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[3].get_text() == "X" && btns[4].get_text() == "X" && btns[5].get_text() == "X"
                    || btns[0].get_text() == "X" && btns[3].get_text() == "X" && btns[6].get_text() == "X"
                {
                    lbl_winner.set_text("X wins!");
                    lbl_xcount.set_text((lbl_xcount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[6].get_text() == "X" && btns[7].get_text() == "X" && btns[8].get_text() == "X" {
                    lbl_winner.set_text("X wins!");
                    lbl_xcount.set_text((lbl_xcount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[0].get_text() == "X" && btns[3].get_text() == "X" && btns[6].get_text() == "X"
                    || btns[2].get_text() == "X" && btns[4].get_text() == "X" && btns[6].get_text() == "X"
                {
                    lbl_winner.set_text("X wins!");
                    lbl_xcount.set_text((lbl_xcount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[1].get_text() == "X" && btns[4].get_text() == "X" && btns[7].get_text() == "X"
                    || btns[0].get_text() == "X" && btns[4].get_text() == "X" && btns[8].get_text() == "X"
                {
                    lbl_winner.set_text("X wins!");
                    lbl_xcount.set_text((lbl_xcount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns.iter().all(|btn| btn.get_text() != "") {
                    lbl_winner.set_text("Draw!");
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[0].get_text() == "O" && btns[1].get_text() == "O" && btns[2].get_text() == "O"
                    || btns[2].get_text() == "O" && btns[5].get_text() == "O" && btns[8].get_text() == "O"
                {
                    lbl_winner.set_text("O wins!");
                    lbl_ocount.set_text((lbl_ocount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[3].get_text() == "O" && btns[4].get_text() == "O" && btns[5].get_text() == "O"
                    || btns[0].get_text() == "O" && btns[3].get_text() == "O" && btns[6].get_text() == "O"
                {
                    lbl_winner.set_text("O wins!");
                    lbl_ocount.set_text((lbl_ocount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[6].get_text() == "O" && btns[7].get_text() == "O" && btns[8].get_text() == "O" {
                    lbl_winner.set_text("O wins!");
                    lbl_ocount.set_text((lbl_ocount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[0].get_text() == "O" && btns[3].get_text() == "O" && btns[6].get_text() == "O"
                    || btns[2].get_text() == "O" && btns[4].get_text() == "O" && btns[6].get_text() == "O"
                {
                    lbl_winner.set_text("O wins!");
                    lbl_ocount.set_text((lbl_ocount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                } else if btns[1].get_text() == "O" && btns[4].get_text() == "O" && btns[7].get_text() == "O"
                    || btns[0].get_text() == "O" && btns[4].get_text() == "O" && btns[8].get_text() == "O"
                {
                    lbl_winner.set_text("O wins!");
                    lbl_ocount.set_text((lbl_ocount.get_text().parse::<i32>().unwrap() + 1).to_string());
                    btns[0].enabled = false;
                    btns[1].enabled = false;
                    btns[2].enabled = false;
                    btns[3].enabled = false;
                    btns[4].enabled = false;
                    btns[5].enabled = false;
                    btns[6].enabled = false;
                    btns[7].enabled = false;
                    btns[8].enabled = false;
                }
    break;
            }

        }
        lbl_winner.draw();
        lbl_owin.draw();
        lbl_xwin.draw();
        lbl_ocount.draw();
        lbl_xcount.draw();
        next_frame().await;
    }
}