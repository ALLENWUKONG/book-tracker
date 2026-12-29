use crate::model::Book;
use std::collections::BTreeMap;

// 生成 Markdown 阅读清单
pub(crate) fn render(username: &str, books: &[Book]) -> String {
    let mut markdown = format!("# {}的阅读清单\n\n", username);

    let mut categories: BTreeMap<&str, Vec<&Book>> = BTreeMap::new();

    for book in books {
        categories.entry(&book.category).or_default().push(book);
    }

    for (category, books) in categories {
        markdown.push_str(&format!("## {category}\n\n"));

        for book in books {
            markdown.push_str(&format!("- **{}**", book.title));

            if !book.author.trim().is_empty() {
                markdown.push_str(&format!("，作者：{}", book.author));
            }

            if !book.read_date.trim().is_empty() {
                markdown.push_str(&format!("，阅读日期：{}", book.read_date));
            }

            markdown.push('\n');
        }

        markdown.push('\n');
    }

    markdown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_book() {
        let books = vec![Book {
            title: "人生".to_owned(),
            category: "文学".to_owned(),
            ..Default::default()
        }];

        let result = render("读者", &books);

        assert_eq!(result, "# 读者的阅读清单\n\n## 文学\n\n- **人生**\n\n");
    }
}
