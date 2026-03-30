use teloxide::{dispatching::dialogue::GetChatId, prelude::*, types::*, utils::command::BotCommands};
use rand::Rng;

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase")]
enum Command {
    #[command(description = "Приветствие")]
    Start,
    Penis,
    R34,
    Dice,
    Sveta,
    Tatar
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();
    log::info!("Запуск бота");


    let bot = Bot::from_env();
    
    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_callback_query().endpoint(callback_handler));

    Dispatcher::builder(bot, handler).enable_ctrlc_handler().build().dispatch().await;


    log::info!("Остановка бота");
}

async fn message_handler(bot: Bot, msg: Message, me: Me) -> ResponseResult<()> {
    if let Some(text) = msg.text() {
        match BotCommands::parse(text, me.username()) {
            Ok(Command::Start) => {
                log::info!("/start");
                let _ = bot.send_message(msg.chat.id, "привет я хуй").reply_to_message_id(msg.id).await;
            }
            Ok(Command::Penis) => {
                log::info!("/penis");
                let _ = bot.send_message(msg.chat.id, "ща отрежу").reply_to_message_id(msg.id).await;
            }
            Ok(Command::R34) => {
                log::info!("/r34");
                let text = format!("https://rule34.xxx/index.php?page=post&s=view&id={}", rand::thread_rng().gen_range(1..17000000));
                log::info!("{}", text);
                let _ = bot.send_message(msg.chat.id, text).await;
            }
            Ok(Command::Dice) => {
                log::info!("/dice");
                let _ = bot.send_dice(msg.chat.id).await;
            }
            Ok(Command::Sveta) => {
                log::info!("/sveta");
                let _ = bot.send_photo(msg.chat.id, InputFile::file("src/photo/svet.jpg")).await;
            }
            Ok(Command::Tatar) => {
                log::info!("/tatar");
                let buttons = vec![
                    vec![InlineKeyboardButton::callback("Да", "tatar_yes"), InlineKeyboardButton::callback("Нет", "tatar_no")]
                ];
                let markup = InlineKeyboardMarkup::new(buttons);
                let text = "Вы татар?";
                let _ = bot.send_message(msg.chat.id, text).reply_markup(markup).await;
            }
            Err(_) => {}
        }
    }

    Ok(())
}

async fn callback_handler(bot: Bot, q: CallbackQuery) -> ResponseResult<()> {
    let data = q.data.clone().unwrap();
    log::info!("Callback Data:{}", *&data);

    let chat_id= q.chat_id().clone().unwrap();
    let message_id = q.message.clone().unwrap().id;
    match data.as_str() {
        "tatar_yes" => {
            let text = "лееее брат, красавчик. дай краба";
            let _ = bot.send_message(chat_id, text).reply_to_message_id(message_id).await;
        }
        "tatar_no" => {
            let text = "ууууу, эйде кит моннан урыс";
            let _ = bot.send_message(chat_id, text).reply_to_message_id(message_id).await;
        }
        _ => {
            let text = format!("ты куда жмал придурок\nCallback Data: {}", *&data);
            let _ = bot.send_message(chat_id, text).reply_to_message_id(message_id).await;
        }
    }
    Ok(())
}