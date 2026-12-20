mod file_conduct;
mod crosshair;
mod config;

fn main() {

    file_conduct::read_config().expect("读取配置文件失败");


}