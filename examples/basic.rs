use std::{env, fs};
use tebiki::{Icon, Image, Result, command, group, menu};

fn main() -> Result<()> {
    fs::create_dir_all("target")?;

    let background = match env::args_os().nth(1) {
        Some(path) => Image::open(path)?,
        None => Image::from_bytes(include_bytes!("assets/background.png").as_slice())?,
    };

    let menu = menu()
        .icon(Icon::Svg(include_str!("assets/icons/wheat.svg").into()))
        .title("小满 · 群聊助手")
        .subtitle("在群里发送下列指令或别名即可使用")
        .columns(2)
        .groups([
            group("日常工具")
                .icon(Icon::Svg(include_str!("assets/icons/wrench.svg").into()))
                .commands([
                    command("/天气")
                        .alias("/预报")
                        .description("查询指定城市未来三天的天气"),
                    command("/提醒")
                        .alias("/闹钟")
                        .description("设置一次性或每日提醒"),
                    command("/翻译").description("自动识别语言并翻译成中文"),
                    command("/汇率").description("按最新汇率换算金额"),
                ]),
            group("群聊互动")
                .icon(Icon::Svg(
                    include_str!("assets/icons/messages-square.svg").into(),
                ))
                .commands([
                    command("/签到")
                        .alias("/打卡")
                        .description("领取今日积分，记录连续签到天数"),
                    command("/排行")
                        .aliases(["/榜单", "/排名"])
                        .description("查看本周群积分排名"),
                    command("/投票").description("发起投票，让群友一起做决定"),
                    command("/抽签").description("从报名的群友中随机抽取一人"),
                ]),
        ])
        .footer("发送「/帮助 天气」查看天气查询的用法和示例");

    menu.clone()
        .render()?
        .save_png("target/basic-no-image.png")?;
    menu.background(background)
        .render()?
        .save_png("target/basic.png")
}
