use std::path::Path;

#[test]
fn textures_fit_raspberry_pi_limit() {
    fn check_directory(dir: &Path) {
        for entry in dir.read_dir().unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                check_directory(&path);
            } else if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
            {
                let (width, height) = image::image_dimensions(&path).unwrap();
                assert!(
                    width.max(height) <= 2048,
                    "{} is {width}x{height}, exceeding the Raspberry Pi limit of 2048 per side",
                    path.display()
                );
            }
        }
    }
    check_directory(Path::new("assets"));
}
