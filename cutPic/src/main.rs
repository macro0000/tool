use clap::Parser;
use image::GenericImageView;
use std::path::PathBuf;

/// 图片裁切工具 - 将图片按行列分割成多份
#[derive(Parser, Debug)]
#[command(name = "cutpic")]
#[command(author, version, about, long_about = None)]
#[command(
    about = "🖼️  图片裁切工具 - 将图片按指定的行列数分割成多个小图片",
    long_about = "🖼️  图片裁切工具\n\n将一张图片按照指定的水平和垂直分割数，均匀裁切成多个小图片。\n适用于制作拼图、图标集、 sprite sheet 等场景。\n\n示例:\n  cutpic -i image.png -w 3 -h 2\n  cutpic -i photo.jpg --width 4 --height 4 --out ./output"
)]
struct Args {
    /// 📁 输入图片路径（支持 PNG, JPG, JPEG, BMP, GIF, WebP 等格式）
    #[arg(short = 'i', long = "input", value_name = "FILE")]
    input: PathBuf,

    /// 📐 水平方向分割数（将宽度分成几份，默认 1）
    #[arg(short = 'w', long = "width", default_value_t = 1, value_name = "NUM")]
    width: u32,

    /// 📏 垂直方向分割数（将高度分成几份，默认 1）
    #[arg(short = 'h', long = "height", default_value_t = 1, value_name = "NUM")]
    height: u32,

    /// 📂 输出目录（默认为输入文件同级目录下的 dist 文件夹）
    #[arg(long = "out", value_name = "DIR", default_value = ".")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // 加载图片
    println!("\n🔄 正在加载图片: {:?}", args.input);
    let img = image::open(&args.input)?;
    let (width, height) = img.dimensions();

    println!("📊 图片尺寸: {}x{} 像素", width, height);
    println!("✂️  分割方式: {}x{} (共 {} 份)", args.width, args.height, args.width * args.height);

    // 计算每个子图的尺寸
    let tile_width = width / args.width;
    let tile_height = height / args.height;

    println!("📏 每块尺寸: {}x{} 像素", tile_width, tile_height);

    // 确定输出目录：如果用户指定了输出目录则使用，否则在输入文件旁边创建 dist 目录
    let output_dir = if args.output != PathBuf::from(".") {
        args.output.clone()
    } else {
        let mut default_output = args.input.parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
        default_output.push("dist");
        default_output
    };

    println!("📁 输出目录: {:?}\n", output_dir);

    // 创建输出目录（如果不存在）
    std::fs::create_dir_all(&output_dir)?;

    // 获取文件名（不含扩展名）和扩展名
    let file_stem = args
        .input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let extension = args
        .input
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png");

    // 裁切并保存每一块
    for row in 0..args.height {
        for col in 0..args.width {
            let x = col * tile_width;
            let y = row * tile_height;

            // 最后一块可能需要调整尺寸以适应剩余部分
            let actual_width = if col == args.width - 1 {
                width - x
            } else {
                tile_width
            };
            let actual_height = if row == args.height - 1 {
                height - y
            } else {
                tile_height
            };

            // 裁切图片
            let tile = img.crop_imm(x, y, actual_width, actual_height);

            // 生成输出文件名
            let index = row * args.width + col + 1;
            let output_filename = format!("{}_{}_{}.{}", file_stem, index, args.width * args.height, extension);
            let output_path = output_dir.join(output_filename);

            // 保存图片
            tile.save(&output_path)?;
            println!("已保存: {:?}", output_path);
        }
    }

    println!("\n✅ 完成! 共生成 {} 张图片", args.width * args.height);
    Ok(())
}
