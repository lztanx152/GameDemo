use bevy::{app::AppExit, prelude::*};
use std::io;

#[derive(Resource)]
struct Input(String);

fn my_runner(mut app: App) -> AppExit {
    // 完成插件构建，包括运行任何必要的清理
    // 这通常由默认运行器完成
    println!("在控制台中输入内容");
    for line in io::stdin().lines() {
        {
            let mut input = app.world_mut().resource_mut::<Input>();
            (*input).0 = line.unwrap();
        }
        app.update();

        if let Some(exit) = app.should_exit() {
            return exit;
        }
    }

    AppExit::Success
}

fn print_system(input: Res<Input>) {
    println!("你输入了: {}", (*input).0);
}

fn exit_system(input: Res<Input>, mut app_exit_reader: MessageWriter<AppExit>) {
    if (*input).0 == "exit" {
        app_exit_reader.write(AppExit::Success);
    }
}

fn main() -> AppExit {
    App::new()
        .insert_resource(Input(String::new()))
        .set_runner(my_runner)
        .add_systems(Update, (print_system, exit_system))
        .run()
}
