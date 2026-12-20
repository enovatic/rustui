use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup9() -> impl IntoView {
    view! {
        <ButtonGroup>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                    <Icon icon=lucide::SEND_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <InputGroup>
                    <InputGroupInput attr:placeholder="Send a message..." />
                    <Tooltip>
                        <TooltipTrigger render=input_group_addon_as(InputGroupAddonAlign::InlineEnd)>
                            <Icon icon=lucide::AUDIO_LINES_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Voice Mode"</TooltipContent>
                    </Tooltip>
                </InputGroup>
            </ButtonGroup>
        </ButtonGroup>
    }
}
