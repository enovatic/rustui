use leptos::prelude::*;
use rustui::*;

struct Sample {
    file: &'static str,
    language: &'static str,
    code: &'static str,
}

static SAMPLES: [Sample; 4] = [
    Sample {
        file: "greeting.tsx",
        language: "tsx",
        code: "export function Greeting({ name }: { name: string }) {
  return <p>Hello {name}</p>
}",
    },
    Sample {
        file: "greeting.py",
        language: "python",
        code: r#"def greeting(name: str) -> str:
    return f"Hello {name}""#,
    },
    Sample {
        file: "greeting.sql",
        language: "sql",
        code: "select id, email
from users
where created_at > now() - interval '7 days';",
    },
    Sample {
        file: "greeting.sh",
        language: "bash",
        code: r#"curl -s https://api.example.com/v1/users \
  -H "Authorization: Bearer $TOKEN""#,
    },
];

#[component]
pub fn CCodeBlock14() -> impl IntoView {
    let tab = |sample: &'static Sample| view! { <TabsTrigger value=sample.file>{sample.file}</TabsTrigger> };
    let panel = |sample: &'static Sample| {
        view! {
            <TabsContent value=sample.file>
                <CodeBlock
                    code=sample.code
                    language=sample.language
                    variant=CodeBlockVariant::Ghost
                    show_line_numbers=true
                >
                    <CodeBlockCopyButton
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconXs
                        class="bg-card hover:bg-muted"
                    />
                </CodeBlock>
            </TabsContent>
        }
    };
    view! {
        <Tabs default_value=SAMPLES[0].file class="w-full max-w-2xl">
            <Frame dense=true spacing=FrameSpacing::Sm>
                <FrameHeader class="flex-row items-center gap-2">
                    <FrameTitle>"Examples"</FrameTitle>
                    <TabsList class="ml-auto bg-transparent">{SAMPLES.iter().map(tab).collect_view()}</TabsList>
                </FrameHeader>
                <FramePanel class="p-0!">{SAMPLES.iter().map(panel).collect_view()}</FramePanel>
            </Frame>
        </Tabs>
    }
}
