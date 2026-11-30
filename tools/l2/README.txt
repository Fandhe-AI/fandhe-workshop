fandhe-workshop の教材（L2 の配布物）

この配布物には、教材をブラウザで開くための小さなサーバ（miniserve）と教材の中身（site/）が入っています。
Rust などの導入は要りません。教材は Chrome で開いてください。

開き方

1. zip を展開する
2. 展開してできた fandhe-workshop-l2 のフォルダの中で、起動スクリプトを実行する

    macOS:   ターミナルでフォルダに移り、./start.sh
    Windows: start.cmd

3. 表示された URL（既定は http://127.0.0.1:8787/）を Chrome で開く

終了は、起動したウインドウで Ctrl-C です。

Chrome 以外のブラウザが開いたとき

macOS の start.sh は、既定のブラウザで URL を自動で開きます。
既定のブラウザが Chrome でなければ、そのタブを閉じ、表示された URL を Chrome に貼って開き直してください。

URL は表示されたものをそのまま使う

http://localhost:8787/ と http://127.0.0.1:8787/ は、ブラウザから見ると別の場所です。
混ぜて使うと、保存した進み具合が見えなくなります。いつも表示された URL（127.0.0.1）で開いてください。
PORT を変えて起動した場合も、番号が変わると別の場所になります。前と同じ番号で起動してください。

macOS で起動しないとき（quarantine の解除）

ブラウザで落とした zip には、macOS が quarantine の属性を付けます。
この配布物には Apple の署名も公証もないため、属性が付いたままだと起動を止められることがあります。
./start.sh が「Killed: 9」と出て終わる、または URL を開いても表示されないときは、
fandhe-workshop-l2 のフォルダの中で次を実行し、属性を外してから、もう一度 ./start.sh を実行してください。

    xattr -dr com.apple.quarantine .

最後の . は、いまいるフォルダ（展開先）を指します。属性が付いていないときは何も出ず、無害です。

ライセンス

miniserve のライセンス文は同梱の LICENSE-miniserve.txt、同梱物の告知は THIRD-PARTY-NOTICES.txt にあります。
