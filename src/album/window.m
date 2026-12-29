// AppKit owns one modeless album window. Only the bundled page can export PNGs.
#import <Cocoa/Cocoa.h>
#import <WebKit/WebKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

@interface CardWindow : NSObject <NSWindowDelegate, WKScriptMessageHandler, WKNavigationDelegate>
@property(nonatomic, strong) NSWindow *window;
@property(nonatomic, strong) WKWebView *view;
@property(nonatomic, copy) NSString *pending;
@property(nonatomic) uint32_t amountRequest;
@property(nonatomic, copy) NSString *command;
@property(nonatomic, strong) NSSharingServicePicker *picker;
@end

static CardWindow *current;

@implementation CardWindow
- (void)windowWillClose:(NSNotification *)note {
    [self.view.configuration.userContentController removeScriptMessageHandlerForName:@"printCard"];
    [self.view stopLoading];
    current = nil;
}
- (void)webView:(WKWebView *)webView decidePolicyForNavigationAction:(WKNavigationAction *)action decisionHandler:(void (^)(WKNavigationActionPolicy))decide {
    decide([action.request.URL.scheme isEqual:@"about"] ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}
- (void)sendState:(NSString *)json {
    if (self.view.loading) {self.pending=json;return;}
    NSString *script=[NSString stringWithFormat:@"window.receive(%@)",json];
    [self.view evaluateJavaScript:script completionHandler:nil];
}
- (void)webView:(WKWebView *)webView didFinishNavigation:(WKNavigation *)navigation {
    if (self.pending) {
        NSString *json=self.pending;
        self.pending=nil;
        [self sendState:json];
    }
}
- (void)report:(NSString *)message {
    [self.view evaluateJavaScript:[NSString stringWithFormat:@"window.report('%@')",message] completionHandler:nil];
}
- (void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message {
    if (!message.frameInfo.isMainFrame || ![message.body isKindOfClass:NSDictionary.class]) return;
    NSDictionary *body=message.body;
    if ([body[@"action"] isEqual:@"amount"] && [body[@"request"] isKindOfClass:NSNumber.class]) {
        self.amountRequest=[body[@"request"] unsignedIntValue];
        return;
    }
    if ([body[@"action"] isEqual:@"close"]) { [self.window close]; return; }
    if ([body[@"action"] isEqual:@"reward"] && [body[@"cmd"] isKindOfClass:NSString.class]) {
        if (!self.command && [body[@"cmd"] length]<96) self.command=body[@"cmd"];
        return;
    }
    NSString *data=body[@"png"], *action=body[@"action"];
    if (![data isKindOfClass:NSString.class] || data.length>12000000 || ![action isKindOfClass:NSString.class]) return;
    NSData *png=[[NSData alloc] initWithBase64EncodedString:data options:0];
    NSImage *image=png ? [[NSImage alloc] initWithData:png] : nil;
    if (!image) { [self report:@"无法生成图片，请重试"]; return; }
    if ([action isEqual:@"copy"]) {
        NSPasteboard *pb=NSPasteboard.generalPasteboard;
        [pb clearContents];
        [self report:[pb setData:png forType:NSPasteboardTypePNG] ? @"已复制图片，可以直接粘贴" : @"未能复制，请保存图片"];
    } else if ([action isEqual:@"save"]) {
        NSSavePanel *panel=NSSavePanel.savePanel;
        if (@available(macOS 11.0,*)) panel.allowedContentTypes=@[UTTypePNG];
        NSString *filename=body[@"name"];
        panel.nameFieldStringValue=[filename isKindOfClass:NSString.class] ? filename.lastPathComponent : @"工位爆金币.png";
        [panel beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result){
            if (result!=NSModalResponseOK) { [self report:@"已取消保存"];return; }
            [self report:[png writeToURL:panel.URL atomically:YES]?@"高清图片已保存":@"保存失败，请检查目录权限"];
        }];
    } else if ([action isEqual:@"share"]) {
        self.picker=[[NSSharingServicePicker alloc] initWithItems:@[image]];
        NSRect bounds=self.view.bounds;
        [self.picker showRelativeToRect:NSMakeRect(bounds.size.width-90,bounds.size.height/2,1,1)
                                ofView:self.view preferredEdge:NSMinXEdge];
        [self report:@"请在系统菜单选择分享方式"];
    }
}
@end

bool album_take_command(unsigned char *dst, size_t capacity) {
    if (!current.command) return false;
    BOOL ok=[current.command getCString:(char *)dst maxLength:capacity encoding:NSUTF8StringEncoding];
    current.command=nil;
    return ok;
}

// Money is requested for one preview only. Never inject it into the album HTML.
uint32_t album_take_amount_request(void) {
    uint32_t request=current.amountRequest;
    current.amountRequest=0;
    return request;
}
void album_amount(uint32_t request, long long cents) {
    @autoreleasepool {
        NSString *script=[NSString stringWithFormat:@"window.showAmount(%u,%lld)",request,cents];
        [current.view evaluateJavaScript:script completionHandler:nil];
    }
}

// Fit next to the widget on its own display when space permits.
static void placeAlbum(NSWindow *win, NSWindow *widget) {
    NSRect screen=(widget.screen ?: NSScreen.mainScreen).visibleFrame;
    NSRect box=NSInsetRect(screen,16,12);
    if (widget && widget.visible) {
        CGFloat left=NSMinX(widget.frame)-NSMinX(box)-16;
        CGFloat right=NSMaxX(box)-NSMaxX(widget.frame)-16;
        if (MAX(left,right)>=740) {
            if (right>left) box.origin.x=NSMaxX(widget.frame)+16;
            box.size.width=MAX(left,right);
        } else if (widget.level>NSNormalWindowLevel) {
            win.level=widget.level;
        }
    }
    NSRect bounds=win.frame;
    bounds.size.width=MIN(NSWidth(bounds), NSWidth(box));
    bounds.size.height=MIN(NSHeight(bounds), NSHeight(box));
    bounds.origin=NSMakePoint(floor(NSMidX(box)-NSWidth(bounds)/2),
                              floor(NSMidY(box)-NSHeight(bounds)/2));
    [win setFrame:bounds display:NO];
}

bool album_visible(void) { return current.window != nil; }
void album_update(const char *state) {
    @autoreleasepool { [current sendState:[NSString stringWithUTF8String:state]]; }
}
void album_open(const char *html,const char *state) {
    @autoreleasepool {
        if (!current) {
            current=[CardWindow new];
            NSWindow *widget=nil;
            for (NSWindow *candidate in NSApp.orderedWindows) {
                if (candidate.visible && [candidate.title isEqual:@"工位爆金币"]) {
                    widget=candidate;
                    break;
                }
            }
            NSRect area=(widget.screen ?: NSScreen.mainScreen).visibleFrame;
            NSRect frame=NSMakeRect(0,0,MIN(1080,area.size.width-40),MIN(800,area.size.height-65));
            NSWindow *win=[[NSWindow alloc] initWithContentRect:frame
              styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskMiniaturizable|NSWindowStyleMaskResizable
              backing:NSBackingStoreBuffered defer:NO];
            win.releasedWhenClosed=NO;
            win.title=@"工位爆金币 · 收工图鉴";
            win.contentMinSize=NSMakeSize(620,490);
            win.delegate=current;
            current.window=win;
            WKWebViewConfiguration *config=[WKWebViewConfiguration new];
            config.websiteDataStore=WKWebsiteDataStore.nonPersistentDataStore;
            [config.userContentController addScriptMessageHandler:current name:@"printCard"];
            WKWebView *view=[[WKWebView alloc] initWithFrame:frame configuration:config];
            view.navigationDelegate=current;
            win.contentView=view;
            current.view=view;
            placeAlbum(win,widget);
            NSString *json=[[NSString stringWithUTF8String:state] stringByReplacingOccurrencesOfString:@"<" withString:@"\\u003c"];
            NSString *page=[[NSString stringWithUTF8String:html] stringByReplacingOccurrencesOfString:@"__STATE__" withString:json];
            [view loadHTMLString:page baseURL:nil];
        } else album_update(state);
        [current.window makeKeyAndOrderFront:nil];
        [NSApp activateIgnoringOtherApps:YES];
    }
}
