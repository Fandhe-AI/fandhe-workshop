//! glue（wasm の入口）が DOM に対して行ってよい操作の契約（TASK-343 3/3）。
//!
//! 呼び出し元は、契約適合試験 `tests/glue_contract.rs`（`glue.rs` のソースを照合する）と、glue を結線する
//! TASK-347 以降の担当である。値だけを持つため wasm 専用にせず、native でも試験できる。
//!
//! 出所は spec の FEND-20（glue の許される操作）・FEND-21（キー処理の不変条件）と、決定記録 D-42
//! （`docs/spec/01-brainstorm.md`、2026-10-12、TASK-1）である。
//!
//! 状態を変える経路は `Component::update` だけである（FEND-2・FEND-20）。glue は App を共有参照でだけ読む
//! （`glue::with_app`）。`dispatch_action` は Runtime が `update` へ届ける入口で、glue は `set_timeout` のコールバックの中
//! （`glue::deliver`）からだけ呼ぶ（TASK-349。FEND-4）。
//! ツリーの構造を変える操作（要素の生成・挿入・削除、HTML や文字列の一括設定、属性の削除）は
//! [`GlueOp`] に無く、許されない。
//!
//! 現状との差（直さず記録する）:
//! - FEND-20 は要素の取得を mount の時の 2 要素とするが、現在の glue は入力のたびに下書きの欄を引く。
//!   契約は取得の呼び出し箇所の数（[`MAX_ELEMENT_LOOKUPS`] 以下）で表し、時点の見直しは TASK-347 以降で行う。
//! - Enter の送信（TASK-275）のため、取得する要素は root・下書きの欄・送信ボタンの 3 要素になる。FEND-20 の
//!   「mount の時に 2 要素」とは異なる。呼び出し箇所は共有の取得関数 1 つにまとめ、数は 2 のまま保つ。
//! - FEND-4 はタイマーのコールバックから `dispatch_action` を呼ぶ前提のため、`tests/state_paths.rs` の規則を
//!   「`deliver` の 1 箇所だけ・`schedule_action` が `set_timeout` を通して呼ぶ」に見直した（TASK-349）。
//! - root の外の Esc（フォーカスなし・root の外の部品。FEND-8・D-42）のため、keydown の受け手が root に加えて
//!   `document` にもなる。root の中の Esc は届けず、二重配送は作らない（`glue::wire_outside_esc`。TASK-353 1/2）。
//! - 上限を超える貼り付けの切り捨て（`beforeinput`。D-60・JUDGE-24。TASK-283）は、下書きの欄の値の反映
//!   （`TextareaSync`）として受ける。選択の位置と貼り付けた文字列（利用者の入力）を読み、描画の結果は読まない。
//!   欄へ書いた後は泡立つ `input` を合成し、上流の通常の入力の経路で状態へ届ける（`glue::wire_paste_clip`）。
//!   この範囲の拡張のため `PARTS_CONTRACT_VERSION` を 2 に上げた（spec の FEND-20・D-65）。
//! - キーで選んだタブへのフォーカス移動（TASK-517 2/2。`a11y::tab_key_target` の契約）のため、`focus` の呼び出しを
//!   `Click`（要素への作用）の範囲に足した。操作の種類は増やしていない（7 種のまま）。許す呼び出しは、選んだタブ 1 要素への
//!   `focus` に限り、要素の取得・値の読み取りは足さない。この範囲の拡張のため `PARTS_CONTRACT_VERSION` を 3 に上げた（spec の FEND-20・D-117）。
//! - 版 4 は、進行の action の payload の変更（`action` の `tick`。spec の FEND-4・D-117）で、glue の操作は変えていない。
//! - 版 5 は、Step に入ったとき（別の Step へ移った・同じ Step に入り直した・復帰で Step が変わった・履歴を読み込んだ・
//!   開いた直後）の右の主操作（入力欄、無ければ最初の選択肢、それも無ければ最初の承認のボタン）1 要素への `focus` を足した
//!   （TASK-457。spec の FEND-20・D-119）。操作の種類・要素の取得の箇所・値の読み取りは増やしていない。glue はタブを
//!   切り替えない（幅 960px 未満で操作タブが選ばれていなければ、ホストが通知しない）。
//! - 版 6 は、復習画面を Esc で閉じたときの、開閉のボタン 1 要素への `focus` を足した（#1096。spec の FEND-20・D-125）。
//!   操作の種類・要素の取得の箇所・値の読み取りは増やしていない。
//! - 版 7 は、その `focus` を、復習画面を開いたとき・閉じたときの、開閉のボタン（上部か章の終わり）1 要素へ広げた
//!   （#1096。spec の FEND-20・D-126）。操作の種類・要素の取得の箇所・値の読み取りは増やしていない。
//! - 版 8 は、処理が終わって停止・早送りのボタンが見えなくなるときの、右の主操作 1 要素への `focus` を足した（そのボタンに
//!   フォーカスがあるときだけ。有無は `:focus` つきのセレクタで、既存の取得の箇所から調べる。spec の FEND-20・SHELL-24・D-134）。
//!   操作の種類・要素の取得の箇所・値の読み取りは増やしていない。
//! - 版 9 は、主操作の順を「最初の選択肢 → 最初の承認のボタン → 入力欄」に改め、同じ Step の中で選択肢・承認のボタンが
//!   新しく出たときにも主操作 1 要素へ `focus` するようにした（#2517。spec の FEND-20・D-149）。
//!   操作の種類・要素の取得の箇所・値の読み取りは増やしていない。
//!
//! キー処理は本文に入れない。ここには不変条件と、決定の受け持ちだけを置く。root の中の Esc は上流の属性
//! （`action::ESC_KEYDOWN_ATTRS`。`main` と `workshop-root` に付く）で届く。root の外の Esc を受ける `document` の
//! リスナーは捕捉の段で登録する（上流の配送による再描画で target が外れ、二重に届くのを避ける。TASK-353 2/2）。
//!
//! 変える場合は、先に spec を直し、`parts::PARTS_CONTRACT_VERSION` を上げる。

/// glue が DOM に対して行ってよい操作（FEND-20 の並び）。これ以外の操作は glue に書かない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlueOp {
    /// 要素の取得（root と下書きの欄。root 配下の探索と `Runtime::root()` に限る）。
    ElementLookup,
    /// 属性の書き込み。
    AttributeWrite,
    /// 要素への作用の呼び出し（click と、キーで選んだタブへの `focus`（版 3）と、Step に入ったときの主操作への `focus`（版 5。spec の D-119）と、復習画面を開閉したときの開閉のボタンへの `focus`（版 6・7。spec の D-125・D-126）と、処理が終わるときの主操作への `focus`（版 8）と、選択肢・承認のボタンが新しく出たときの主操作への `focus`（版 9））。
    Click,
    /// タイマー。
    Timer,
    /// keydown の受け取り。
    KeydownReceive,
    /// 変換中の印の読み取りと、変換の終わりの受け取り。
    CompositionMark,
    /// 下書きの欄の値の反映。
    TextareaSync,
}

impl GlueOp {
    /// 全操作。FEND-20 の並び順。
    pub const ALL: [GlueOp; 7] = [
        GlueOp::ElementLookup,
        GlueOp::AttributeWrite,
        GlueOp::Click,
        GlueOp::Timer,
        GlueOp::KeydownReceive,
        GlueOp::CompositionMark,
        GlueOp::TextareaSync,
    ];

    /// 識別と診断用の固定の名前。
    pub const fn name(self) -> &'static str {
        match self {
            GlueOp::ElementLookup => "element-lookup",
            GlueOp::AttributeWrite => "attribute-write",
            GlueOp::Click => "click",
            GlueOp::Timer => "timer",
            GlueOp::KeydownReceive => "keydown-receive",
            GlueOp::CompositionMark => "composition-mark",
            GlueOp::TextareaSync => "textarea-sync",
        }
    }
}

/// 要素の取得の呼び出し箇所の上限（root と下書きの欄の 2 要素）。
pub const MAX_ELEMENT_LOOKUPS: usize = 2;

/// キー処理の受け持ち。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyHandlingOwner {
    /// glue が受け持つ。属性にはせず、上流への要望も出さない（D-42）。
    Glue,
}

/// Enter・Tab・Space の状態依存の `preventDefault` の受け持ち（D-42）。
pub const STATEFUL_PREVENT_DEFAULT_OWNER: KeyHandlingOwner = KeyHandlingOwner::Glue;

/// root の外の Esc の受け持ち（D-42。root の中の Esc は上流の属性が受け持つ）。結線先は `glue::wire_outside_esc`（TASK-353 1/2）。
pub const OUTSIDE_ROOT_ESC_OWNER: KeyHandlingOwner = KeyHandlingOwner::Glue;

/// Tab で `preventDefault` するか（FEND-21）。候補が開いていて、入力欄に文字があるときだけ真である。
///
/// 変換中は前提の外（FEND-10・JUDGE-16 の範囲）で、ここでは扱わない。修飾キー付きの Enter（JUDGE-22）は版 2 で `Nothing`（`preventDefault` なし）に確定しており、ここでは扱わない。
pub const fn tab_prevents_default(candidates_open: bool, input_has_text: bool) -> bool {
    candidates_open && input_has_text
}
