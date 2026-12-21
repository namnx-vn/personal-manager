# Personal Workbench — Kế hoạch sản phẩm và triển khai

**Trạng thái:** Đề xuất để phát triển theo từng giai đoạn  
**Đối tượng:** Người dùng cá nhân làm Developer, Technical Lead, BA và làm việc với AI Agent  
**Nguyên tắc:** Local-first, modular, automation-first; không phụ thuộc cloud để chạy các chức năng cốt lõi.

## 1. Mục tiêu sản phẩm

Phát triển Personal Manager thành một workbench desktop giúp người dùng chuẩn bị môi trường làm việc, mở đúng công cụ theo dự án, theo dõi các dịch vụ cục bộ và chạy những automation đã cấu hình.

Ứng dụng đóng vai trò điểm điều khiển và launcher. Nó không thay thế IDE, Git client, lịch, hệ thống quản lý công việc hay ứng dụng AI chuyên dụng khi các ứng dụng đó đã làm tốt công việc của mình.

### Công việc chính cần hỗ trợ

1. Kiểm tra trạng thái VPN, WSL và proxy mà không nhầm trạng thái tiến trình với kết nối mạng đầu cuối.
2. Mở Chrome profile, workspace dự án, IDE và terminal bằng thao tác ngắn.
3. Xem trạng thái repository và các tác vụ đang chạy.
4. Chạy automation đã được người dùng cấu hình, có log và khả năng dừng.
5. Tập hợp tài liệu, prompt và project context ở máy cá nhân.

### Nguyên tắc sản phẩm

- **Local-first:** cấu hình và dữ liệu cá nhân ở máy người dùng; đồng bộ từ xa là tùy chọn tương lai.
- **Mỗi module độc lập:** có màn hình, trạng thái, cấu hình và hành động riêng; không tạo plugin framework trước khi có nhu cầu thực tế.
- **Automation có giới hạn:** hiển thị trước việc sẽ chạy, dùng executable và arguments riêng, ghi nhận kết quả; thao tác phá hủy hoặc ảnh hưởng hệ thống cần xác nhận.
- **Trạng thái có căn cứ:** phân biệt `Unknown`, `Running`, `Ready`, `Degraded`, `Failed`; không hiển thị số liệu minh họa như số agent, CPU hoặc task nếu chưa có nguồn dữ liệu thật.
- **Không làm thay công cụ chuyên dụng:** ưu tiên mở/điều phối các công cụ đang dùng thay vì xây lại toàn bộ chức năng của chúng.
- **Bảo vệ công việc công ty:** tuân thủ chính sách IT; không gửi profile VPN, logs, tài liệu nội bộ, prompts hoặc credentials ra ngoài.

## 2. Phạm vi kỹ thuật theo repository hiện tại

Repository hiện là ứng dụng Windows viết bằng Rust 2021, `eframe/egui`, dùng WSL2 Ubuntu, OpenVPN, Tinyproxy/FoxyProxy và Windows Credential Manager. Kế hoạch này tiếp tục trên nền tảng đó.

- Không chuyển sang Electron hoặc Tauri trong roadmap này. Việc đổi runtime không tự tạo thêm giá trị sản phẩm và sẽ làm tăng chi phí đóng gói, bảo mật và bảo trì.
- Tiếp tục dùng giao diện native `egui`; tách module theo nhu cầu khi mã tăng lên thay vì dựng framework trước.
- Giữ VPN credentials trong Windows Credential Manager. Không lưu secrets trong SQLite/JSON, logs, command-line arguments hay project files.
- Dữ liệu cấu hình nhỏ tiếp tục dùng JSON có version/migration. Chỉ thêm SQLite khi cần truy vấn/search cho nhiều project, task hoặc tài liệu.
- Không thay đổi Windows-wide proxy, routes, firewall hoặc certificates nếu chưa có thiết kế, kiểm chứng và chấp thuận riêng.

## 3. Cấu trúc điều hướng mục tiêu

Thanh điều hướng có thể thu gọn. Command Palette `Ctrl+K` và Quick Actions là lối tắt dùng chung, không thay thế sidebar.

```text
WORKSPACE
  Overview
  Projects
  Tasks                         (giai đoạn sau)
  Calendar                      (giai đoạn sau)

DEVELOPER
  Network
  Browsers
  Dev Tools
  Git Manager
  AI Agents
  Automation

PERSONAL
  Knowledge                     (giai đoạn sau)
  Files                         (giai đoạn sau)
  Finance                       (giai đoạn sau, tùy chọn)

  Settings
```

Chỉ hiển thị module đã triển khai. Không thêm các mục giả hoặc màn hình trống vào sidebar.

### Overview / Dashboard

- **Status:** VPN, tunnel, Tinyproxy, port loopback và WSL; dùng cùng nguồn với trang Network.
- **Quick Actions:** Connect/Disconnect managed VPN, mở Chrome Dev, mở project đã lưu, mở terminal/IDE, mở command palette.
- **Projects:** danh sách gần đây và hành động mở workspace.
- **Activity:** các hành động do app thực hiện, ví dụ bắt đầu/kết thúc tiến trình. Log phải giới hạn kích thước và loại bỏ secrets.
- **Tasks/Agents/resources:** chỉ hiển thị khi đã tích hợp một nguồn dữ liệu thật; không dựng các số liệu demo.

Dashboard không được tuyên bố VPN đã kiểm tra internet nội bộ nếu chưa có probe đầu-cuối được cấu hình và xác minh. CPU/RAM chỉ thêm khi có collector ổn định và người dùng bật chức năng đó.

### Design system và bản thiết kế màn hình

#### Hướng thị giác

- **Phong cách:** desktop workbench tối, gọn và thiên về công cụ; lấy cảm hứng từ density của VS Code/PowerToys và hierarchy rõ như Linear, nhưng không sao chép giao diện hoặc nhồi mọi module vào Dashboard.
- **Theme mặc định:** Dark. Chuẩn bị token để có thể thêm Light/System về sau; chưa cần làm theme switcher trong P0.
- **Màu nền:** `#101319`; **surface:** `#1B2029`; **surface raised:** `#232A35`; **border:** `#303946`.
- **Primary:** `#70D5B6`; hover/selected tint dùng teal tối có đủ tương phản.
- **Text primary:** `#E6EAF0`; **secondary:** `#A4ADBA`; **disabled:** `#747F8D`.
- **Status:** success xanh lá nhạt, warning vàng hổ phách, error đỏ dịu; luôn kèm chữ/icon, không chỉ dựa vào màu.
- **Font:** Segoe UI trên Windows, fallback sans-serif mặc định. Code/path dùng monospace hệ thống; chỉ bundle Inter/JetBrains Mono nếu có lý do và quyền phân phối rõ.
- **Đo đạc:** kiểm tra contrast text/control, focus ring, DPI scaling và keyboard navigation trên Windows; không lấy mã màu làm bằng chứng duy nhất về accessibility.

#### Khung ứng dụng

```text
┌──────────────────────┬──────────────────────────────────────────────┐
│ Personal Workbench   │ Overview                     Search   Ctrl+K │
│ [Search commands]   │ Good morning, Nam                             │
│                      │                                              │
│ WORKSPACE            │ ┌──────────────┐ ┌─────────────┐ ┌─────────┐ │
│  Overview            │ │ Company VPN  │ │ WSL / Proxy │ │ Projects│ │
│  Projects            │ │ Connected*   │ │ Ready*      │ │ 3 recent│ │
│                      │ └──────────────┘ └─────────────┘ └─────────┘ │
│ DEVELOPER            │                                              │
│  Network             │ Quick actions                                │
│  Browsers            │ [Connect VPN] [Chrome Dev] [Open project]    │
│  Dev Tools            │ [Terminal]    [New agent]  [Command palette] │
│  Git Manager          │                                              │
│  AI Agents            │ Recent projects          Activity            │
│  Automation           │ SGR_EVS                  VPN check completed  │
│                      │ Personal Manager         Chrome Dev opened   │
│ PERSONAL             │                                              │
│  Knowledge            │ * Chỉ hiển thị khi probe hiện tại trả kết quả│
│  Settings             │                                              │
└──────────────────────┴──────────────────────────────────────────────┘
```

Dashboard ưu tiên scan nhanh: status ở đầu, hành động thường dùng ngay dưới, project gần đây và activity ở cuối. Dùng các khối bề mặt phẳng, border nhẹ và khoảng cách nhất quán; tránh gradient, shadow dày và các card đồng dạng không mang ý nghĩa. Không hiển thị ngày, tên cá nhân, số liệu CPU/RAM, task count hoặc agent count giả trong dữ liệu sản phẩm.

#### Bố cục trang chính

```text
Network
┌─────────────────────────────────────────────────────────────┐
│ VPN connection                              [Connect]       │
│ Company profile · Ubuntu-24.04                               │
├──────────────────────────┬──────────────────────────────────┤
│ Tunnel       Available   │ Tinyproxy        Available       │
│ Loopback port Available  │ Internal access  Not tested      │
├──────────────────────────┴──────────────────────────────────┤
│ Recent activity / Connection log                    [Expand] │
└─────────────────────────────────────────────────────────────┘

Project detail
┌─────────────────────────────────────────────────────────────┐
│ SGR_EVS                                      [Open workspace]│
│ Repo path · branch · dirty state                             │
├─────────────────────┬───────────────────────────────────────┤
│ Apps & websites     │ Recent activity / project notes       │
└─────────────────────┴───────────────────────────────────────┘
```

- **Network:** hành động VPN nổi bật; health checks là các hàng compact. `Connected` phải ghi nguồn, ví dụ “OpenVPN reported”; internal access chỉ hiện kết quả khi probe thật chạy.
- **Browsers:** mỗi profile là hàng có tên, profile directory, flags/warnings và nút Open. Chrome Dev hiển thị cảnh báo `--disable-web-security` thường trực. Proxy status riêng, không gộp với VPN health.
- **Projects:** danh sách searchable bên trái/nội dung workspace bên phải; chi tiết Git và apps xuất hiện khi tích hợp tương ứng. Không tự thực thi startup commands của repo khi mở project.
- **Settings:** nhóm theo General, Network, Browser, Storage và Security; dùng form compact, mỗi setting có mô tả ngắn. Settings không chiếm Dashboard; thao tác nguy hiểm hoặc lưu credentials tách rõ khỏi cài đặt hiển thị.
- **Automation / Agents (tương lai):** run list có trạng thái, thời gian chạy, cancel và per-step result; không dùng animation để thay cho trạng thái thật.

#### Component và tương tác

- **Sidebar:** rộng khoảng 220–250 px, thu gọn thành icon rail khi cửa sổ hẹp; active module dùng nền teal tint và dấu hiệu focus rõ.
- **Top bar:** tiêu đề trang, command search/`Ctrl+K`, action phụ theo trang; không lặp logo/eyebrow ở mọi section.
- **Primary action:** một hành động chính mỗi vùng; Connect/Run dùng primary teal. Stop/Disconnect dùng style riêng dễ nhận biết nhưng không tạo cảm giác nguy hiểm nếu hành động có thể phục hồi.
- **Status row:** tên probe bên trái, state/value bên phải, tooltip hoặc secondary text giải thích nguồn và thời điểm check.
- **Inputs:** labels trên field, đủ contrast; password luôn masked, không tự show; path có truncate + copy/open affordance khi có hỗ trợ.
- **Feedback:** action trả trạng thái ngay tại module; lỗi nêu nguyên nhân và bước khắc phục; tiến trình dài có progress/elapsed time/cancel.
- **Keyboard:** `Ctrl+K` palette, `Ctrl+1..n` điều hướng tùy chọn, Tab/Shift+Tab di chuyển focus, Enter chạy action, Escape đóng dialog. Không chiếm shortcut phổ biến của editor khi app không focus.
- **Dialog:** dùng cho xác nhận thao tác có tác động; mô tả rõ app sắp làm gì, path/process/đích liên quan và nút Cancel làm lựa chọn an toàn mặc định.
- **Window sizing:** thiết kế ở 1100×760 px; sidebar collapse ở khoảng 900 px; dưới đó đổi dashboard cards thành một cột và giữ scroll dọc. Kiểm tra Windows DPI 100–200%.

#### Trạng thái cần có cho từng trang

Mỗi module phải thiết kế đủ: loading/starting, ready, degraded, empty, error, disabled/unavailable. Giữ thông tin hữu ích khi service lỗi; không để trang trắng. Dữ liệu stale phải có nhãn thời gian hoặc `Checking…`, không trình bày như trạng thái mới.

#### Design acceptance

1. Dark theme có contrast đọc được ở text, input, inactive/hovered/selected/disabled buttons.
2. Dashboard trong lần mở đầu không chứa số liệu demo hoặc khẳng định dịch vụ chưa kiểm chứng.
3. Người dùng nhìn ra hành động chính trong vài giây và có thể chạy Connect, Chrome Dev, Open project từ Quick Actions.
4. Sidebar thu gọn được; layout không cắt text ở 860 px và hoạt động ở 100%, 150%, 200% DPI.
5. Mọi thao tác có focus visible; các chức năng chính dùng được bằng keyboard.
6. Settings, logs và cảnh báo bảo mật không lấn át trạng thái/hành động chính của trang.

## 4. Danh mục module và thứ tự ưu tiên

| Module | Phạm vi ban đầu | Ưu tiên |
|---|---|---|
| Network & VPN | Trạng thái rõ ràng, health checks hiện có, lifecycle và proxy an toàn | P0 |
| Browser Manager | Chrome thường/dev/work profile, profile riêng, bookmark/website groups | P0 |
| Project Workspace | Danh sách project, repo/folder, lệnh mở IDE/terminal, workspace profile | P0 |
| Dashboard & Quick Actions | Tổng quan dữ liệu thật, mở tác vụ thường dùng | P0 |
| Command Palette | Tìm và chạy commands đã đăng ký; phím `Ctrl+K` | P1 |
| Git Manager | Status/diff/branch trước; hành động ghi thay đổi có xác nhận | P1 |
| Developer Toolbox | JSON, Base64, UUID, regex, hash, diff; xử lý local | P1 |
| System Monitor | WSL, process do app quản lý, port/service probes có giới hạn | P1 |
| AI Agent Workspace | Mở CLI/app, project context, prompt/skill references và handoff | P1 |
| Automation Center | Chạy workflow đã lưu, lịch sử, timeout, hủy và quyền rõ ràng | P1 |
| Knowledge Base | Markdown notes, snippets, search, liên kết project | P2 |
| Tasks & Calendar | Todo/reminders local; tích hợp lịch là tùy chọn riêng | P2 |
| File Manager | Tìm kiếm, backup/restore và thao tác có preview | P2 |
| API Manager | HTTP collections/environments, secrets qua Credential Manager | P2 |
| Personal Finance | Thu chi/subscription | P3, chỉ nếu còn nhu cầu |
| Secure Vault | Chỉ quản lý tham chiếu tới credentials/keyring, không tự tạo kho bí mật riêng | P2 hoặc bỏ |

### Định nghĩa phạm vi module P0

- **Network:** quản lý một VPN profile hiện tại trước. Nâng state machine, process ownership, lỗi và cleanup; đánh giá proxy có thể thoát trực tiếp khi VPN lỗi. Kill switch là epic riêng, không thuộc P0.
- **Browsers:** giữ Chrome Dev launcher; bổ sung profile definitions và website groups sau khi đường dẫn/profile được kiểm tra. Không tuyên bố mọi traffic Chrome đi qua VPN.
- **Projects:** lưu tên, folder/repository, công cụ và website liên quan. Giai đoạn đầu chỉ mở đường dẫn/app đã cấu hình; không tự chạy script tùy ý.
- **Dashboard:** là read-only tổng quan cộng các quick actions hiện có. Chỉ hiện trạng thái đã có nguồn kiểm tra.

## 5. Work Mode và Command Palette

### Command Palette

`Ctrl+K` mở hộp tìm kiếm command. Command có tên dễ hiểu, mô tả ngắn, module nguồn và mức ảnh hưởng.

- Giai đoạn đầu: `Open Chrome Dev`, `Connect Company VPN`, `Disconnect Managed VPN`, `Open project`, `Open Settings`.
- Tìm kiếm theo tên và alias; phím mũi tên chọn, Enter chạy, Escape đóng.
- Mỗi command gọi cùng service/action như nút giao diện; không có đường thực thi shell riêng.
- Command gây thay đổi hoặc dùng quyền cao phải cho biết tác động và yêu cầu xác nhận.

### Work Mode

Work Mode là workflow có thứ tự, không phải một script khổng lồ. Ví dụ `Start Company Work`:

1. Kiểm tra cấu hình project và các app cần mở.
2. Khởi động/kiểm tra WSL nếu người dùng đã chọn.
3. Yêu cầu kết nối VPN managed; chờ health checks đã xác định.
4. Mở Chrome profile và các website đã cấu hình.
5. Đọc Git status và báo nếu có thay đổi chưa commit.
6. Mở IDE/terminal ở project folder.
7. Báo rõ bước thành công, bỏ qua hoặc thất bại.

Mỗi bước cần timeout và trạng thái. Không tự retry đăng nhập, không tự đẩy code/deploy, không che bước thất bại. `End Work` chỉ dừng tiến trình do app sở hữu; không kill process theo tên diện rộng.

## 6. Kiến trúc ứng dụng đề xuất

Tách cấu trúc dần khi có module thực tế. Không cần event bus, plugin loader hoặc service registry tổng quát ngay từ đầu.

```text
src/
  main.rs                 # khởi tạo cửa sổ, theme, App
  app/
    navigation.rs        # page/sidebar, command routing
    dashboard.rs
  modules/
    network/              # UI + domain state
    browser/
    projects/
    git/
    automation/
    agents/
    toolbox/
  services/
    process.rs            # start/stop process do app quản lý
    wsl.rs
    config.rs
    credential_store.rs
    health.rs
  storage/
    json_config.rs        # config nhỏ, có schema version
    database.rs           # chỉ tạo khi P2 cần data relations/search
```

### Ranh giới module

- UI gửi một action có kiểu tới module/service; không chạy shell từ code render giao diện.
- Module sở hữu state/config của nó; shared data phải có owner rõ ràng.
- Process manager lưu PID/handle và metadata do app tạo, có cơ chế stop an toàn và cleanup.
- Command Registry chỉ thêm khi có Command Palette; registry gọi lại actions của module.
- Event bus chỉ thêm nếu cần cập nhật bất đồng bộ xuyên nhiều module; hiện tại channels của VPN là đủ.
- Cấu hình có `schema_version`; khi đổi schema, migration phải giữ được cấu hình hiện có.

### Dữ liệu local

- **JSON:** app settings, UI preferences, profiles nhỏ.
- **SQLite (đánh giá ở P2):** projects, workflows, notes/tasks nếu cần quan hệ, filter và tìm kiếm.
- **Credential Manager:** password/token. Database chỉ lưu key/reference, không lưu secret.
- **Logs:** giới hạn số dòng/dung lượng, redaction và retention; raw VPN logs không tự export.
- **Backup/Export:** cho phép người dùng xem nội dung sẽ xuất; mặc định loại credentials và thông tin công ty nhạy cảm.

## 7. Ranh giới an toàn và quyền

| Tác vụ | Chính sách đề xuất |
|---|---|
| Mở ứng dụng, folder, URL | Executable/URL đã cấu hình; truyền arguments riêng, không ghép shell string |
| Chạy script | User-selected/allow-listed script, hiển thị path và arguments trước khi chạy; timeout, cancel, logs đã redaction |
| Git | Status/diff read-only mặc định; pull/reset/checkout/push cần preview và xác nhận theo từng hành động |
| VPN/WSL | Chỉ trusted profiles; thao tác root có audit; không kill process rộng; không lưu password trong command line |
| Proxy | Bind loopback-only; không đổi Windows global proxy; không cho traffic managed đi thẳng khi tunnel lỗi nếu đang tuyên bố fail-closed |
| Firewall/routes/DNS/certificates | Thiết kế và test riêng; cần chấp thuận rõ trước khi áp dụng trên máy thật |
| AI/Cloud | Không gửi context tự động; từng integration phải nói rõ dữ liệu được gửi và dùng credential store |
| Project paths | Hiển thị path thực trước lần chạy đầu; không mặc định trust executable hooks trong repository |

**Kill switch:** chưa có. Chỉ bắt đầu sau khi khảo sát routing, DNS, IPv6, WSL/NAT và phương thức rollback; cần test VPN up/down/reconnect và chứng minh traffic không fallback. Không flush firewall toàn cục.

## 8. Roadmap và tiêu chí hoàn thành

Thực hiện theo iteration có thể review, không cam kết ngày lịch trước khi biết quỹ thời gian. Mỗi iteration kết thúc bằng demo local, cập nhật CONTEXT.md và kết quả kiểm tra.

### Phase 0 — Nền tảng và an toàn hiện trạng

1. Xác nhận trạng thái repo, build baseline và cấu hình hiện tại.
2. Kiểm tra VPN lifecycle, process ownership, proxy fallback, credential cleanup và log redaction.
3. Giữ UI shell dark hiện tại; kiểm tra tương phản, resize, bàn phím và trạng thái loading/error.
4. Thêm state model có kiểu cho VPN và health checks; không thêm auto-reconnect mặc định.
5. Viết acceptance checklist/manual test cho WSL, proxy, Chrome profile và app restart.

**Hoàn thành khi:** build/checks đạt; UI không báo connected dựa vào dữ liệu cũ; lỗi WSL/proxy thể hiện rõ; không có secret trong config/log; manual network behavior được ghi đúng mức kiểm chứng.

### Phase 1 — Daily Workbench

1. Dashboard dùng trạng thái từ Network module thật.
2. Quick Actions cho Connect, Disconnect, Chrome Dev và Open Settings.
3. Browser profile definitions: executable, profile directory, flags, label; warning cho profile có security flags.
4. Project list local: tên, đường dẫn, repository và actions mở folder/IDE/terminal.
5. Mở Command Palette với các commands hiện có.

**Hoàn thành khi:** thao tác lặp thường ngày chạy từ Dashboard/Palette; không tự mở khi startup nếu chưa bật; lỗi đường dẫn hiển thị cụ thể; profile Chrome tách biệt và không claim routing không kiểm chứng.

### Phase 2 — Developer workspace

1. Git Manager read-only: branch, dirty state, ahead/behind nếu lấy được từ local repository.
2. Diff preview và xác nhận trước pull/checkout/reset/push.
3. Developer Toolbox xử lý local, có giới hạn kích thước input và không lưu dữ liệu mặc định.
4. System Monitor chỉ theo dõi WSL/process do app quản lý/port được người dùng cấu hình.
5. Đánh giá SQLite dựa trên số lượng projects và yêu cầu search; nếu chưa cần thì giữ JSON.

**Hoàn thành khi:** repository không bị sửa bởi thao tác xem; mọi hành động ghi có preview/confirmation; tool xử lý dữ liệu nhạy cảm chỉ local và không log input.

### Phase 3 — Automation và AI Agent Workspace

1. Workflow định nghĩa bằng các bước có kiểu, không cho phép nội dung UI tùy ý chạy shell.
2. Run history, per-step timeout, cancel, exit status và log redaction.
3. Tích hợp AI trước tiên ở mức launcher/context handoff: mở CLI/app, tạo context bundle local, lưu handoff file do người dùng chọn.
4. Nếu tích hợp API, thiết lập opt-in, credential trong Windows Credential Manager, xác nhận dữ liệu gửi và provider.
5. Work Mode chạy workflow đã preview; bước VPN/network có trạng thái và cổng xác nhận phù hợp.

**Hoàn thành khi:** người dùng biết mỗi bước chạy gì, ở đâu và với quyền nào; có thể hủy; lỗi một bước không bị báo thành công toàn workflow; không gửi project/company context ra ngoài ngoài lựa chọn cụ thể.

### Phase 4 — Knowledge và productivity

1. Markdown notes/snippets local và tìm kiếm.
2. Liên kết note với project, prompt, decision record hoặc handoff.
3. Tasks/reminders local; calendar integration là tùy chọn và có kiểm soát dữ liệu.
4. File search/backup chỉ sau khi có preview, undo/restore và quy tắc loại trừ.
5. Finance là module opt-in riêng, không nằm trong MVP.

**Hoàn thành khi:** có export/backup dễ hiểu; dữ liệu cá nhân không bắt buộc sync; xóa/di chuyển có cơ chế khôi phục phù hợp.

### Phase 5 — Độ hoàn thiện desktop

- System tray và quick actions sau khi lifecycle app đã ổn định.
- Notifications cho hành động có ý nghĩa; không lặp cảnh báo polling.
- Windows startup opt-in có nút tắt và trạng thái minh bạch.
- Installer, upgrade/migration, uninstall và backup cấu hình.
- Keyboard navigation, high contrast, DPI scaling và kiểm tra ở nhiều kích thước cửa sổ.

## 9. Definition of Done chung

- Mục tiêu và hành vi invalid/error được mô tả trước implementation.
- Có test cho pure logic; integration test dùng synthetic fixtures, không dùng VPN profile hay dữ liệu thật.
- Chạy `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; ghi rõ blocker.
- Windows acceptance ghi riêng với build/test tự động; không suy diễn một loại kiểm tra thành loại khác.
- Không log credentials, VPN profile, raw internal URLs hoặc nội dung project nhạy cảm.
- Mọi tác vụ chạy nền có owner, trạng thái, timeout/cancel phù hợp và cleanup.
- UI phân biệt trạng thái app biết, không biết và chưa kiểm chứng.
- Cập nhật `CONTEXT.md` về quyết định, file, kiểm tra, blocker và next action.

## 10. Rủi ro, phụ thuộc và quyết định còn mở

### Rủi ro cần xử lý sớm

1. **VPN/proxy fail-open:** proxy hiện có thể chạy trước khi tunnel sẵn sàng; chưa có kill switch đã kiểm chứng.
2. **WSL root và OpenVPN profile hooks:** profile có thể chạy lệnh; chỉ dùng profile tin cậy, review quyền và đường dẫn.
3. **Tiến trình bị mồ côi:** cần process ownership và cleanup trước khi làm Work Mode.
4. **AI data leakage:** context có thể gồm code/tài liệu công ty; không tự gửi ra provider.
5. **Automation quyền rộng:** script tùy ý có thể xóa dữ liệu hoặc thay đổi máy; cần giới hạn và xác nhận.
6. **Scope creep:** không triển khai đủ 14 modules trong một đợt; dùng acceptance và priority để chốt từng iteration.

### Quyết định cần chốt trước từng phase

- Projects lưu trong JSON trước hay cần SQLite ngay sau khi thống kê số lượng và search use cases?
- AI module chỉ launcher/handoff local hay sẽ gọi API/CLI bên ngoài? Provider nào được phép?
- Git commands read-only trước hay cần fetch/pull; cách xác nhận và credential handling ra sao?
- Notes/tasks có cần encryption at rest hay chỉ lưu local theo Windows account? Không tự tạo hứa hẹn secure vault nếu chưa thiết kế khóa.
- System tray chạy liên tục có phù hợp với hành vi auto-connect VPN hiện tại không?
- Lịch/calendar, finance và file manager có nhu cầu thật không, hay loại khỏi roadmap?

## 11. Bước tiếp theo được đề xuất

Hoàn thành P0 của Network/VPN lifecycle và xác nhận trạng thái Chrome profile; sau đó viết một implementation brief riêng cho **Phase 1 — Daily Workbench** gồm Dashboard, Quick Actions, Browser profiles và Project list. Chỉ sau khi scope và acceptance của Phase 1 được thống nhất mới triển khai thêm module.
