# Project: BrainQuest – Daily Brain Training Platform

## 1. Project Overview

Build a modern, interactive, server-side rendered web application for daily brain-training games.

The platform should provide multiple short puzzle games that improve:
- Logical reasoning
- Analytical thinking
- Pattern recognition
- Vocabulary and memory
- Spatial reasoning
- Mathematical thinking
- Concentration and problem-solving

The application should have a gamified learning experience with user authentication, daily challenges, streak management, XP points, levels, achievements, leaderboards, and game progression.

**Important branding requirement:**
- Create an entirely independent product identity.
- Never display LinkedIn or any other third-party platform name.
- Do not use third-party logos, trademarks, screenshots, or proprietary assets.
- Implement original game interfaces and independently written puzzle-generation logic.
- Use original UI, typography, icons, colors, and branding.

## 2. Technology Stack

### Backend
- Rust
- Axum web framework
- Tokio async runtime
- SQLx database toolkit
- Serde serialization
- Argon2 password hashing
- Tower middleware
- Tracing for structured logging

### Frontend
- Server-side rendering (SSR)
- Rust-based Askama templates
- HTML5
- Vanilla JavaScript for interactions
- Core CSS (no Tailwind or Bootstrap)
- Progressive enhancement
- Fetch API where asynchronous interactions are needed

### Database
- SQLite
- SQLx migrations
- Foreign keys enabled
- Proper indexes
- Transaction-based data updates

### Architecture
Use a modular monolithic architecture with clearly separated domain modules.

Keep business logic independent from HTTP handlers and UI templates.

## 3. Game Collection

Implement the following nine original puzzle games.

### Game 1: Queens
Route: /games/queens

Gameplay:
- Display a grid with multiple colored regions.
- Player must place exactly one queen in every row.
- Exactly one queen in every column.
- Exactly one queen in every colored region.
- Queens cannot touch each other diagonally.
- Support click-to-place and click-to-remove.
- Validate the puzzle interactively.
- Generate multiple grid sizes and difficulty levels.

Skills: Logical reasoning and constraint solving.

### Game 2: Tango
Route: /games/tango

Gameplay:
- Display a grid containing two symbols: Sun and Moon.
- Fill all cells according to the puzzle rules.
- Each row and column must have equal numbers of each symbol.
- No three identical symbols can appear consecutively.
- Respect any predefined equality or inequality relationships between cells.
- Validate completed puzzles.

Skills: Pattern recognition and logical deduction.

### Game 3: Pinpoint
Route: /games/pinpoint

Gameplay:
- Display five clues, one at a time.
- Find the common category connecting all clues.
- Allow users to submit an answer.
- Reveal clues progressively.
- Award higher scores for fewer clues used.
- Provide explanations after completion.

Skills: Analytical thinking and association.

### Game 4: Crossclimb
Route: /games/crossclimb

Gameplay:
- Display word-based trivia questions.
- Each answer must follow a defined word ladder.
- Players must transform words by changing one letter at a time.
- Validate each intermediate word.
- Include hints and difficulty progression.

Skills: Vocabulary and memory.

### Game 5: Zip
Route: /games/zip

Gameplay:
- Display a grid with predefined numbered cells.
- Connect numbers in sequential order.
- Create a continuous path covering all required cells.
- Prevent invalid paths and overlapping moves.
- Support mouse and touch interactions.
- Validate the completed path.

Skills: Spatial reasoning and planning.

### Game 6: Mini Sudoku
Route: /games/mini-sudoku

Gameplay:
- Implement 6×6 Sudoku.
- Use numbers 1–6.
- Every row and column must contain unique numbers.
- Each defined subgrid must contain unique numbers.
- Support notes, erase, undo and redo.
- Include difficulty levels.
- Add a timer and mistake counter.

Skills: Logic and concentration.

### Game 7: Patches
Route: /games/patches

Gameplay:
- Display a grid with different shapes and numerical clues.
- Players must place or arrange shapes according to puzzle constraints.
- Support rotating and flipping shapes.
- Validate placement and coverage.
- Include progressively challenging levels.

Skills: Visual thinking and spatial problem-solving.

### Game 8: Wend
Route: /games/wend

Gameplay:
- Display a letter grid.
- Connect adjacent letters to create valid words.
- Support mouse, keyboard and touch interactions.
- Validate words against an original dictionary dataset.
- Award points based on word length and difficulty.
- Avoid duplicate word submissions.

Skills: Word recognition and vocabulary.

### Game 9: Sumbreak
Route: /games/sumbreak

Gameplay:
- Display numbered cells.
- Allow merging compatible numbers using the defined mathematical rules.
- Implement a clear target-number objective.
- Support undo and reset.
- Add progressively harder mathematical challenges.
- Display score and move count.

Skills: Mathematical thinking and calculation.

**Important:** Every game must have an independent game engine, rules, validation logic, puzzle data and difficulty configuration.

Do not implement fake games or static mockups. Every game must be playable.

## 4. Application Architecture

Follow a professional Rust folder structure.

Suggested structure:

brainquest/
│
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── README.md
├── rustfmt.toml
├── .gitignore
│
├── migrations/
│   ├── 001_create_users.sql
│   ├── 002_create_sessions.sql
│   ├── 003_create_games.sql
│   ├── 004_create_puzzles.sql
│   ├── 005_create_game_sessions.sql
│   ├── 006_create_user_progress.sql
│   ├── 007_create_streaks.sql
│   ├── 008_create_achievements.sql
│   ├── 009_create_user_achievements.sql
│   ├── 010_create_leaderboards.sql
│   └── 011_create_daily_challenges.sql
│
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── app.rs
│   │
│   ├── database/
│   │   ├── mod.rs
│   │   ├── connection.rs
│   │   └── migrations.rs
│   │
│   ├── routes/
│   │   ├── mod.rs
│   │   ├── auth.rs
│   │   ├── dashboard.rs
│   │   ├── games.rs
│   │   ├── progress.rs
│   │   ├── leaderboard.rs
│   │   └── profile.rs
│   │
│   ├── middleware/
│   │   ├── mod.rs
│   │   ├── authentication.rs
│   │   ├── csrf.rs
│   │   └── rate_limit.rs
│   │
│   ├── models/
│   │   ├── mod.rs
│   │   ├── user.rs
│   │   ├── game.rs
│   │   ├── puzzle.rs
│   │   ├── game_session.rs
│   │   ├── progress.rs
│   │   ├── streak.rs
│   │   └── achievement.rs
│   │
│   ├── services/
│   │   ├── mod.rs
│   │   ├── auth_service.rs
│   │   ├── game_service.rs
│   │   ├── progress_service.rs
│   │   ├── streak_service.rs
│   │   ├── xp_service.rs
│   │   ├── level_service.rs
│   │   ├── achievement_service.rs
│   │   └── leaderboard_service.rs
│   │
│   ├── games/
│   │   ├── mod.rs
│   │   ├── traits.rs
│   │   ├── queens/
│   │   ├── tango/
│   │   ├── pinpoint/
│   │   ├── crossclimb/
│   │   ├── zip/
│   │   ├── sudoku/
│   │   ├── patches/
│   │   ├── wend/
│   │   └── sumbreak/
│   │
│   ├── repositories/
│   │   ├── mod.rs
│   │   ├── user_repository.rs
│   │   ├── game_repository.rs
│   │   ├── progress_repository.rs
│   │   └── achievement_repository.rs
│   │
│   ├── errors/
│   │   ├── mod.rs
│   │   └── app_error.rs
│   │
│   └── utils/
│       ├── mod.rs
│       ├── password.rs
│       ├── validation.rs
│       └── date_time.rs
│
├── templates/
│   ├── layouts/
│   │   ├── base.html
│   │   ├── auth.html
│   │   └── game.html
│   ├── components/
│   │   ├── navbar.html
│   │   ├── sidebar.html
│   │   ├── game_card.html
│   │   ├── progress_card.html
│   │   ├── streak_card.html
│   │   ├── level_badge.html
│   │   └── achievement_card.html
│   ├── pages/
│   │   ├── home.html
│   │   ├── login.html
│   │   ├── register.html
│   │   ├── dashboard.html
│   │   ├── game_catalog.html
│   │   ├── game_detail.html
│   │   ├── profile.html
│   │   ├── achievements.html
│   │   └── leaderboard.html
│   └── errors/
│
└── static/
    ├── css/
    │   ├── reset.css
    │   ├── variables.css
    │   ├── typography.css
    │   ├── layout.css
    │   ├── components.css
    │   ├── utilities.css
    │   ├── responsive.css
    │   └── games/
    │       ├── queens.css
    │       ├── tango.css
    │       ├── sudoku.css
    │       └── puzzles.css
    │
    ├── js/
    │   ├── app.js
    │   ├── auth.js
    │   ├── dashboard.js
    │   ├── game-engine.js
    │   ├── progress.js
    │   └── games/
    │
    ├── images/
    └── icons/

Keep the structure modular. Add further files wherever needed.

## 5. Authentication System

Implement complete authentication.

Features:
- User registration.
- Login and logout.
- Email validation.
- Secure password hashing using Argon2id.
- Session-based authentication.
- Persistent login with secure session cookies.
- Password reset flow.
- Change password.
- User profile.
- Protected dashboard.
- Guest mode for trying selected puzzles.
- Account deletion.

Security requirements:
- HttpOnly cookies.
- Secure cookies in production.
- SameSite protection.
- CSRF protection.
- Login rate limiting.
- SQL injection protection.
- Input validation.
- Never store plain-text passwords.
- Never expose sensitive user information.

Store sessions in SQLite and invalidate them on logout.

## 6. User Dashboard

Create an interactive dashboard.

Display:

1. Welcome message.
2. Current user level.
3. Total XP.
4. Current streak.
5. Longest streak.
6. Games completed.
7. Total play time.
8. Weekly activity graph.
9. Daily challenges.
10. Recommended games.
11. Recent game history.
12. Achievement progress.

Dashboard should be visually clean, informative and responsive.

## 7. Streak Management

Implement a reliable daily streak system.

Business rules:

- A streak increases when a user completes at least one valid puzzle per calendar day.
- Use a configurable application timezone, defaulting to UTC, while allowing users to select their timezone.
- Completing multiple puzzles on the same day counts as one streak day.
- If the user plays on consecutive calendar days, increase the streak.
- If the user misses a calendar day, reset the current streak.
- Preserve the longest streak.
- Store the last completed activity date.
- Prevent duplicate streak updates.
- Update streaks transactionally.
- Do not allow users to manipulate dates to generate streaks.

Display:
- Current streak.
- Longest streak.
- Calendar heatmap.
- Daily completion status.
- Weekly and monthly activity.

Add milestone rewards at 3, 7, 14, 30, 60 and 100 days.

## 8. XP and Level Management

Create a centralized XP system.

Suggested XP rewards:

| Activity | XP |
|---|---:|
| Complete an easy puzzle | 10 |
| Complete a medium puzzle | 20 |
| Complete a hard puzzle | 35 |
| Complete daily challenge | 30 |
| Perfect completion | 15 bonus |
| First game of the day | 5 bonus |
| Achievement unlocked | Variable |

Prevent XP farming:
- Only award completion XP once per puzzle attempt.
- Validate completion on the server.
- Apply appropriate rate limits.
- Never trust XP values submitted by the frontend.

Suggested levels:

| Level | Total XP |
|---|---:|
| 1 | 0 |
| 2 | 100 |
| 3 | 250 |
| 4 | 450 |
| 5 | 700 |
| 6 | 1,000 |
| 7 | 1,400 |
| 8 | 1,900 |
| 9 | 2,500 |
| 10 | 3,200 |

After level 10, use a configurable progression formula.

Display:
- Current level.
- XP earned.
- XP required for next level.
- Animated progress bar.
- Level-up notification.
- Level-specific achievements.

## 9. Game Unlocking and Difficulty Progression

Implement a level-based unlocking system.

Each game should have multiple difficulty tiers:

- Beginner
- Easy
- Medium
- Hard
- Expert

Progression example:

- Start with Beginner difficulty unlocked.
- Complete 3 Beginner puzzles to unlock Easy.
- Complete 5 Easy puzzles to unlock Medium.
- Complete 7 Medium puzzles to unlock Hard.
- Complete 10 Hard puzzles to unlock Expert.

Use server-side validation for unlocking.

Additional rules:
- Games can have independent progression.
- Users should see locked and unlocked levels.
- Locked levels must explain their unlock requirements.
- Show progress toward the next unlock.
- Store completed puzzle IDs.
- Allow replay of previously unlocked levels.
- Never remove previously earned progression.
- Do not require perfect scores unless explicitly configured.

## 10. Daily Challenges

Build a daily challenge system.

Features:
- One featured challenge every day.
- Rotate across different game types.
- Assign difficulty based on user progression.
- Award bonus XP.
- Track daily completion.
- Display challenge expiration.
- Maintain a daily challenge history.
- Prevent duplicate rewards.
- Add weekly challenge collections.

Make sure every user gets a valid challenge even if the application has just started.

## 11. Achievement System

Create achievements such as:

- First Steps – Complete your first puzzle.
- Brain Starter – Complete 10 puzzles.
- Consistency – Reach a 7-day streak.
- Dedicated Mind – Reach a 30-day streak.
- Puzzle Master – Complete 100 puzzles.
- Perfect Solver – Complete a puzzle without mistakes.
- Speed Thinker – Complete a puzzle within a target time.
- Explorer – Play all nine game types.
- Expert Mind – Complete an Expert puzzle.

Achievements should be configurable in the database.

## 12. Leaderboard

Implement:
- Daily leaderboard.
- Weekly leaderboard.
- Monthly leaderboard.
- All-time leaderboard.

Rank users by earned XP during the selected period.

Use privacy-friendly public display names.

Avoid exposing email addresses or personal account details.

## 13. Core CSS Design System

Use pure CSS.

Do not use Tailwind, Bootstrap, Material UI or other CSS frameworks.

Create a reusable design system.

### CSS Variables

Define design tokens in variables.css.

Include:
- Primary color.
- Secondary color.
- Accent color.
- Background colors.
- Surface colors.
- Text colors.
- Muted text colors.
- Border colors.
- Success, warning and danger colors.
- Typography scale.
- Spacing scale.
- Border radius.
- Shadows.
- Transitions.
- Z-index values.

### Typography

Use a modern readable font system.

Define:
- Display typography.
- Heading typography.
- Body typography.
- Small text.
- Labels.
- Buttons.
- Numerical/statistical typography.

Use consistent font weights and line heights.

### Spacing

Define a consistent spacing scale.

Example:
- 4px
- 8px
- 12px
- 16px
- 24px
- 32px
- 48px
- 64px

Avoid random margin and padding values.

### Component-Based Styling

Create reusable component classes for:

- Buttons.
- Cards.
- Inputs.
- Forms.
- Navigation.
- Sidebar.
- Modals.
- Dropdowns.
- Tooltips.
- Badges.
- Progress bars.
- Game boards.
- Game cells.
- Difficulty indicators.
- Achievement cards.
- Statistics cards.
- Toast notifications.
- Empty states.
- Loading skeletons.

### Themes

Implement:
- Light theme.
- Dark theme.
- Theme persistence.
- System theme preference.

Use CSS custom properties for easy theme switching.

## 14. UI/UX Requirements

Design a modern, interactive and premium-looking interface.

Visual direction:
- Minimalist.
- Modern SaaS dashboard.
- Clean typography.
- Rounded cards.
- Subtle shadows.
- Soft background colors.
- Smooth micro-interactions.
- Clear visual hierarchy.
- Attractive data visualizations.

### Main Navigation

Include:
- Dashboard.
- All Games.
- Daily Challenge.
- Progress.
- Achievements.
- Leaderboard.
- Profile.
- Settings.

### Home Page

Include:
- Product introduction.
- Game previews.
- Benefits of brain training.
- How it works.
- Daily challenge preview.
- Registration and login CTA.

### Game Catalog

Display all nine games using reusable game cards.

Each card should contain:
- Original game icon.
- Game name.
- Short description.
- Brain skill category.
- Difficulty.
- User progress.
- Lock/unlock status.
- Play button.

### Game Interface

Every game page should have:
- Game instructions.
- Difficulty indicator.
- Timer.
- Score.
- Progress.
- Hint button.
- Undo/reset where appropriate.
- Pause button where appropriate.
- Interactive game board.
- Success animation.
- Completion summary.
- Retry option.
- Next puzzle option.

Provide responsive layouts for mobile, tablet and desktop.

Ensure keyboard accessibility and touch support.

## 15. Database Design

Use SQLite with proper relational design.

Create the following core tables:

### users
- id
- username
- email
- password_hash
- timezone
- created_at
- updated_at
- is_active

### sessions
- id
- user_id
- session_token_hash
- expires_at
- created_at

### games
- id
- slug
- name
- description
- skill_category
- is_active

### puzzles
- id
- game_id
- difficulty
- puzzle_data
- solution_hash
- created_at

### game_sessions
- id
- user_id
- puzzle_id
- status
- score
- mistakes
- time_taken
- started_at
- completed_at

### user_progress
- id
- user_id
- game_id
- current_level
- unlocked_difficulty
- completed_count
- total_xp

### user_stats
- user_id
- total_xp
- current_level
- current_streak
- longest_streak
- total_games_completed
- total_play_time

### daily_activity
- id
- user_id
- activity_date
- games_completed
- xp_earned

### achievements
- id
- code
- name
- description
- xp_reward

### user_achievements
- id
- user_id
- achievement_id
- unlocked_at

### daily_challenges
- id
- challenge_date
- puzzle_id
- bonus_xp

### user_daily_challenges
- id
- user_id
- challenge_id
- completed_at
- reward_claimed

Add appropriate:
- Foreign keys.
- Unique constraints.
- Indexes.
- Check constraints.
- Created and updated timestamps.

Use database transactions for all operations involving XP, streaks, puzzle completion, achievements and progression.

## 16. API and Routing

Use server-side rendered routes.

Suggested routes:

Public:
- GET /
- GET /games
- GET /games/:slug
- GET /login
- GET /register
- POST /auth/register
- POST /auth/login
- POST /auth/logout

Authenticated:
- GET /dashboard
- GET /profile
- GET /progress
- GET /achievements
- GET /leaderboard
- GET /daily-challenge

Game operations:
- POST /api/games/:slug/start
- POST /api/games/:slug/validate
- POST /api/games/:slug/hint
- POST /api/games/:slug/complete
- GET /api/games/:slug/progress

Additional:
- GET /api/user/stats
- GET /api/user/streak
- GET /api/user/achievements
- GET /api/leaderboard

Use consistent JSON response formats and appropriate HTTP status codes.

## 17. Important Business Logic

Implement the following rules:

1. A game is completed only after server-side validation.
2. Never trust client-submitted scores, XP, difficulty or completion status.
3. Every game attempt must have a unique ID.
4. Duplicate completion requests must not generate duplicate rewards.
5. Save game state periodically where appropriate.
6. Restore unfinished games after login.
7. Use UTC timestamps in the database.
8. Calculate streaks using the user's configured timezone.
9. Make puzzle generation deterministic where a puzzle ID requires reproducibility.
10. Validate puzzle uniqueness where the game requires a unique solution.
11. Add a configurable hint penalty.
12. Ensure unlocked content remains accessible.
13. Prevent leaderboard manipulation.
14. Add server-side validation for all game actions.
15. Handle concurrent requests safely using transactions and database constraints.
16. Handle empty states, failed requests and expired sessions gracefully.

## 18. Testing

Write automated tests.

Backend:
- Authentication tests.
- Session management tests.
- XP calculations.
- Level progression.
- Streak calculations.
- Achievement unlocking.
- Daily challenge assignment.
- Puzzle validation.
- Duplicate reward prevention.

Game engines:
- Valid puzzle tests.
- Invalid move tests.
- Completion tests.
- Edge cases.
- Puzzle generator tests.

Integration:
- User registration and login.
- Start and resume games.
- Complete games and earn XP.
- Streak updates.
- Level unlocking.
- Daily challenge completion.

Use Rust unit and integration tests.

## 19. Performance and Security

- Use async database operations.
- Configure SQLite connection pooling.
- Enable WAL mode where appropriate.
- Add proper indexes.
- Avoid N+1 queries.
- Use prepared SQL statements.
- Implement rate limiting.
- Validate all input.
- Add CSRF protection.
- Use secure session tokens.
- Do not expose internal errors.
- Add structured logging.
- Use environment-based configuration.
- Add graceful shutdown.
- Use security headers.

## 20. Development Phases

Build in the following order:

Phase 1:
- Initialize Rust project.
- Configure Axum, Tokio, SQLx and Askama.
- Configure SQLite.
- Build migrations.
- Establish base application architecture.

Phase 2:
- Implement registration.
- Implement login/logout.
- Implement secure sessions.
- Build authentication middleware.

Phase 3:
- Create the CSS design system.
- Build shared UI components.
- Implement SSR layouts.
- Create home page and dashboard.

Phase 4:
- Build the shared game engine interface.
- Implement Queens.
- Implement Tango.
- Implement Pinpoint.
- Implement Crossclimb.
- Implement Zip.
- Implement Mini Sudoku.
- Implement Patches.
- Implement Wend.
- Implement Sumbreak.

Phase 5:
- Implement game saving and resuming.
- Implement scoring.
- Implement XP and levels.
- Implement streaks.
- Implement level unlocking.
- Implement achievements.

Phase 6:
- Implement daily challenges.
- Implement leaderboards.
- Implement profile and statistics.
- Add progress visualizations.

Phase 7:
- Implement comprehensive testing.
- Optimize database queries.
- Review security.
- Improve mobile responsiveness.
- Prepare production deployment.

## 21. Final Development Instructions

- First inspect the existing project and its dependencies.
- Do not unnecessarily recreate or reinstall existing dependencies.
- Work incrementally.
- Maintain clean, readable and maintainable Rust code.
- Use proper Rust modules and error handling.
- Keep game engines independent.
- Keep UI components reusable.
- Avoid putting business logic inside route handlers.
- Avoid giant files.
- Avoid duplicated code.
- Use migrations instead of manually creating tables.
- Do not use mock data for actual gameplay.
- Seed the database with initial game definitions, levels and achievements.
- Ensure all nine games are functional.
- Ensure the application works without external paid APIs.
- Do not leave unfinished TODOs or placeholder implementations.
- Run cargo fmt, cargo check, cargo test and resolve errors after implementation.
- Document setup, environment variables, database migrations and deployment.

**Expected result:** A complete, production-oriented, responsive brain-training platform with nine playable puzzle games, secure authentication, persistent game progress, daily streaks, XP, levels, achievements and an independent modern design system.