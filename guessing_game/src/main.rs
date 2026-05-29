// 引入输入输出库到当前作用域。io 库来自于标准库， 标准库也被称为 std
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    // rand v0.10.1版本已经被默认集成到标准库中，所以不需要再引入
    // 生成一个1到100之间的随机数
    let secret_number = rand::random_range(1..=100);

    println!("The secret number is: {}", secret_number);

    println!("Please input your guess.");

    // 创建一个可变字符串变量，用于存储用户输入的猜测
    // mut 表示可变, 不加 mut 表示不可变
    // ::语法表示 new 是 String 类型的一个关联函数
    let mut guess = String::new();

    // 读取用户输入的行，并将其存储到 guess 变量中
    io::stdin()
        // read_line 方法用于读取用户输入的行，并将其存储到 guess 变量中
        // &mut 表示可变引用， 引用是 Rust 中的一种指针，用于访问和修改数据
        .read_line(&mut guess)
        // expect 方法用于处理错误，如果读取失败，则打印 "Failed to read line" 并退出程序
        .expect("Failed to read line");

    // 打印用户输入的猜测 ，{} 是占位符，用于插入 guess 变量的值
    println!("You guessed: {}", guess);

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
