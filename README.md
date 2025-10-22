# sakura-fmo-rs

[GitHub repository](https://github.com/tukinami/sakura-fmo-rs)

## これは何?

伺かのデータ共有に使われる`SakuraFMO`のためのライブラリです。Rust製。

**開発中のものです**

## 使い方

```rust
use sakura_fmo_rs::SakuraFMOReader;

// Read FMO with default name `Sakura`.
let fmo_reader = match SakuraFMOReader::new(None) {
    Ok(Some(v)) => v,
    Ok(None) => {
        println!("No Sakura FMO");
        return;
    }
    Err(e) => {
        // Error handlling
        eprintln!("Error: {:?}", e);
        return;
    }
};
assert_eq!(fmo_reader.name(), "Sakura");

let fmo = fmo_reader.read().unwrap();
assert!(!fmo.ghosts().is_empty());
```

## 使用ライブラリ

いずれも敬称略。ありがとうございます。

+ [encoding](https://github.com/lifthrasiir/rust-encoding) / Kang Seonghoon
+ [windows-rs](https://github.com/microsoft/windows-rs) / Microsoft Corporation

## ライセンス

MITにて配布いたします。

## 作成者

月波 清火 (tukinami seika)

[GitHub](https://github.com/tukinami)
