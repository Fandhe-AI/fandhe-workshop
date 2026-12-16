# スペシャリストの相談役の生成元と作り直し

`CLAUDE.md` の「スペシャリストスキル」節から移した。

相談役（`.claude/agents/specialists/`）と `.claude/rules/specialist-delegation.md` は、上流の
`init-claude-specialist`（agent-specialist-skills の `a911e1a`）で生成した。生成に一度使うだけなので repo には入れていない。
入れる `designer-*` を変えて作り直すときは、`make install-skills` の後に上流を固定した commit で一時的に取り込んで流し、
取り込んだものは commit しない。
