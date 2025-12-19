use tl_content_core::visitor::{ContentVisitor, VisitContext};
use tl_content_core::{ContentBlock, ContentDocument, InlineContent, InlineSpan};
use tl_search::TlSearch;
use wasm_bindgen::JsValue;

pub struct Adapter {
    search: TlSearch,

    title: String,
    body: String,
}

impl Adapter {
    pub fn add(&mut self, document: ContentDocument) {
        // 可选：用 document.meta.title 覆盖（如果有）
        if self.title.is_empty() {
            if let Some(meta_title) = document.meta.title {
                self.title = meta_title;
            }
        }

        // 开始遍历
        traverse_blocks(&document.blocks, self, &[]);

        // 清理标题
        if self.title.is_empty() {
            self.title = "无标题".to_string();
        }

        // 最终追加到搜索引擎
        self.search.add(
            document.id,
            self.title.clone(),
            self.body.trim().to_string(),
        );

        // 清空 body，准备下一个文档
        self.body.clear();
    }

    pub fn remove(&mut self, id: &str) {
        self.search.remove(id);
    }

    pub fn search(&mut self,query: &str, limit: usize) -> JsValue{
        self.search.search(query,limit)
    }

    pub fn suggest(&mut self,prefix: &str) -> JsValue{
        self.search.suggest(prefix)
    }


}

impl ContentVisitor for Adapter {
    fn enter_block(&mut self, block: &ContentBlock, ctx: &VisitContext) {
        match block {
            ContentBlock::Heading { level, content } => {
                let text = get_inline_content(content);
                self.body.push_str(&text);
            }
            ContentBlock::Paragraph { content } => {
                let text = get_inline_content(content);
                self.body.push_str(&text);
            }
            ContentBlock::Code { language, code } => {
                self.body.push_str(&code);
            }
            ContentBlock::Table {
                alignment,
                header,
                rows,
            } => {
                for item in header {
                    self.body.push_str(&get_inline_content(item));
                    self.body.push(' ')
                }
                self.body.push('\n');
                for row in rows {
                    for content in row {
                        self.body.push_str(&get_inline_content(content));
                    }
                    self.body.push('\n');
                }
                self.body.push('\n');
            }
            ContentBlock::List { .. } | ContentBlock::Quote { .. } | ContentBlock::Divider => {}
        }
    }

    fn exit_block(&mut self, block: &ContentBlock, ctx: &VisitContext) {}

    fn visit_inline(&mut self, span: &InlineSpan) {
        todo!()
    }
}

pub fn traverse_blocks<'a, V: ContentVisitor>(
    blocks: &'a [ContentBlock],
    visitor: &mut V,
    ancestors: &'a [ContentBlock], // 祖先切片（从根到直接父）
) {
    for block in blocks {
        // 计算当前深度和上下文
        let depth = ancestors.len() + 1;
        let ctx = VisitContext {
            ancestors,
            depth,
            parent: ancestors.last(),
        };

        // 进入当前块
        visitor.enter_block(block, &ctx);

        // 递归处理容器块的子块
        match block {
            ContentBlock::List { items, .. } | ContentBlock::Quote { content: items } => {
                // 构建新的祖先栈：当前祖先 + 当前块
                let mut new_ancestors = ancestors.to_vec();
                new_ancestors.push(block.clone());

                // 递归遍历子块
                traverse_blocks(items, visitor, &new_ancestors);
            }
            _ => {
                // 无需额外处理
            }
        }

        // 3. 退出当前块
        visitor.exit_block(block, &ctx);
    }
}

fn get_inline_content(content: &InlineContent) -> String {
    let mut result = String::new();
    for span in &content.spans {
        match span {
            InlineSpan::Text(str)
            | InlineSpan::Emphasis(str)
            | InlineSpan::Strong(str)
            | InlineSpan::Code(str)
            | InlineSpan::Image { alt: str, .. }
            | InlineSpan::Strikethrough(str)
            | InlineSpan::Html(str) => {
                result.push_str(str);
            }
            InlineSpan::Link { text, url } => {
                result.push_str(text);
                result.push('(');
                result.push_str(url);
                result.push_str(")\n");
            }
        }
    }
    result
}
