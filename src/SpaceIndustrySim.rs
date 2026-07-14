// ============================================================================
// SYSTEM DYNAMICS SIMULATION: THE SOLAR SYSTEM ECONOMY WITH STOCHASTIC EVENTS
// ============================================================================

use std::fs::File;
use std::io::Write;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DividendPolicy {
    GovernmentMandated,
    VoluntaryCorporate,
    NoDividends,
}

#[derive(Debug, Clone)]
pub struct PolicyConfig {
    pub name: &'static str,
    pub tax_tariff_rate: f64,        // Flat tax/tariff rate on off-planet corporate output sold to Earth
    pub state_subsidy_rate: f64,     // Government funding injected directly into space R&D
    pub open_market_freedom: f64,    // Multiplier for private capital deployment and deployment velocity
    
    // AI Timeline Settings
    pub white_collar_ai_start_year: usize,
    pub white_collar_ai_saturation_years: usize, // Years to reach full economic adoption
    pub white_collar_gdp_impact_earth: f64,       // Multiplier for AI productivity on terrestrial GDP growth
    
    pub manual_labor_ai_start_year: usize,
    pub manual_labor_ai_saturation_years: usize,  // Years to reach full autonomous physical deployment
    pub manual_labor_scaling_space: f64,          // Exponential boost to off-planet GDP growth from robotic workforces
    
    // AI Regulation Settings
    pub ai_regulation_factor: f64,                // 0.0 (totally prohibited/stifled) to 1.0 (fully open/accelerated)

    // Corporate Capital Allocation Settings
    pub buyback_utilization_rate: f64,            // Percentage of repatriated space cash deployed into stock buybacks (0.0 to 1.0)

    pub dividend_policy: DividendPolicy,          // GovernmentMandated, VoluntaryCorporate, NoDividends
    pub space_company_defection: bool,            // Whether off-planet corporations have defected and built a sovereign nation
    pub hostile_defection: bool,                  // If defected, whether they do not cooperate with Earth (totally hostile cut-off)
    pub nationalization: bool,                    // Whether Earth governments nationalize the space assets / stock shares on Earth
}

#[derive(Debug, Clone)]
pub struct MarketState {
    pub year: usize,
    pub earth_gdp: f64,
    pub space_gdp: f64,
    pub earth_liquidity_pool: f64,   // Circulating physical/fiat cash on Earth
    pub corporate_cash_on_earth: f64,// Cash space corps hold on Earth for buybacks/dividends
    pub spcx_shares: f64,
    pub rklb_shares: f64,
    pub lunr_shares: f64,
    pub spcx_price: f64,
    pub rklb_price: f64,
    pub lunr_price: f64,
    pub spy_price: f64,
    pub spy_space_pct: f64,
    pub aivy_price: f64,             // Benchmark price of AIVY (AI Industry ETF)
    pub white_collar_adoption: f64,  // Saturation factor (0.0 to 1.0)
    pub manual_labor_adoption: f64,  // Saturation factor (0.0 to 1.0)
    pub liquidity_deadlock_triggered: bool,
    pub price_index: f64,            // Cumulative inflation price index (starts at 1.0 in 2026)
    pub yearly_inflation: f64,       // Inflation rate in the current year
    pub inflation_history: Vec<f64>, // List of yearly inflation rates for averaging

    // Active Run Specific Stochastic Flags
    pub current_space_company_defection: bool,
    pub current_hostile_defection: bool,
    pub current_nationalization: bool,
    pub current_ai_regulation_factor: f64,  // 1.0 is free; if regulated, drops.
    pub defection_year: Option<usize>,
}

pub fn get_activation(year: usize, start_year: usize, saturation_years: usize) -> f64 {
    if year < start_year {
        0.0
    } else if year >= start_year + saturation_years {
        1.0
    } else {
        let t = (year - start_year) as f64 / saturation_years as f64;
        // Clean logistic S-curve interpolation
        3.0 * t * t - 2.0 * t * t * t
    }
}

/// Sigmoid function mapping space size ratio to a threshold-driven probability.
/// If ratio = 1.0 (space_gdp = earth_gdp), then sig(0.0) = 0.5 (50% likelihood).
/// As ratio grows, likelihood pushes to 100%.
pub fn compute_sigmoid_probability(space_gdp: f64, earth_gdp: f64) -> f64 {
    if earth_gdp <= 0.0 {
        return 1.0;
    }
    let ratio = space_gdp / earth_gdp;
    // Multiplier of 4.0 controls the steepness of the transition around the 1.0 midpoint
    let x = 4.0 * (ratio - 1.0);
    1.0 / (1.0 + (-x).exp())
}

impl MarketState {
    pub fn new() -> Self {
        Self {
            year: 2026,
            earth_gdp: 65.0,            // $65 Trillion base
            space_gdp: 0.5,             // $500 Billion base
            earth_liquidity_pool: 20.0, // Liquid cash available for transactions
            corporate_cash_on_earth: 0.1,
            spcx_shares: 1_000_000.0,
            rklb_shares: 5_000_000.0,
            lunr_shares: 10_000_000.0,
            spcx_price: 145.0,          // Starting prices based on current market inputs
            rklb_price: 11.0,
            lunr_price: 5.0,
            spy_price: 500.0,
            spy_space_pct: 0.01,        // ~1% of current index is space-facing
            aivy_price: 100.0,          // AI-focused Benchmarks starting price
            white_collar_adoption: 0.0,
            manual_labor_adoption: 0.0,
            liquidity_deadlock_triggered: false,
            price_index: 1.0,
            yearly_inflation: 0.0,
            inflation_history: Vec::new(),

            current_space_company_defection: false,
            current_hostile_defection: false,
            current_nationalization: false,
            current_ai_regulation_factor: 1.0,
            defection_year: None,
        }
    }

    /// Set up a MarketState matching the defaults of a PolicyConfig for deterministic baseline.
    pub fn initialize_from_policy(&mut self, policy: &PolicyConfig) {
        self.current_space_company_defection = policy.space_company_defection;
        self.current_hostile_defection = policy.hostile_defection;
        self.current_nationalization = policy.nationalization;
        self.current_ai_regulation_factor = policy.ai_regulation_factor;
    }

    /// Executes a single-year step of the solar system economy with Stochastic Events
    pub fn step_stochastic(&mut self, policy: &PolicyConfig, rng: &mut impl Rng, enable_randomness: bool) {
        let prev_liquidity = self.earth_liquidity_pool;
        let next_year = self.year + 1;
        self.year = next_year;

        // 0. Perform Stochastic Event Roll (FOMO, Cascades, Nationalization conflicts)
        if enable_randomness {
            // Check if cooperation established after 10 years of defection
            if self.current_space_company_defection && self.current_hostile_defection {
                if let Some(def_yr) = self.defection_year {
                    if self.year >= def_yr + 10 {
                        self.current_hostile_defection = false; // Turn into cooperation
                    }
                }
            }

            // A: AI Safety regulation roll (FOMO means it's regulated severely on some chance, but doesn't easily last or apply to space)
            // Roll for unexpected severe AI regulation Event (e.g. 5% chance per year if not currently regulated)
            if self.current_ai_regulation_factor > 0.4 && rng.gen_bool(0.05) {
                self.current_ai_regulation_factor = 0.3; // Stifling regulation!
                
                // Severe AI regulation hampers Earth AND has a chance to kick off defection because space corps refuse restrictions.
                let prob_defection_from_regulation = compute_sigmoid_probability(self.space_gdp, self.earth_gdp);
                if !self.current_space_company_defection && rng.gen_bool(prob_defection_from_regulation) {
                    self.current_space_company_defection = true;
                    self.defection_year = Some(self.year);
                    // Roll for hostile defect on 20% chance
                    if rng.gen_bool(0.20) {
                        self.current_hostile_defection = true;
                    }
                }
            } else if self.current_ai_regulation_factor < 0.99 && rng.gen_bool(0.25) {
                // FOMO recovery: AI deregulation rolls have a high 25% chance of restoring deregulation as nations rush for productivity
                self.current_ai_regulation_factor = 1.0;
            }

            // B: Sovereign Nationalization vs Off-planet Defection Roll (Only if not already defected)
            if !self.current_space_company_defection {
                // Baseline nationalization attempt chance increases as space GDP approach/surpass earth
                let space_to_earth_ratio = self.space_gdp / self.earth_gdp;
                let nationalization_attempt_baseline = 0.02 + (space_to_earth_ratio * 0.08).min(0.20);
                
                if rng.gen_bool(nationalization_attempt_baseline) {
                    // Attempt nationalization: Defection probability is A% driven by the Sigmoid curve
                    let defection_probability = compute_sigmoid_probability(self.space_gdp, self.earth_gdp);
                    
                    if rng.gen_bool(defection_probability) {
                        // Attempt fails! Space companies defect instead since they have the high ground
                        self.current_space_company_defection = true;
                        self.defection_year = Some(self.year);
                        self.current_nationalization = false; // Failed attempt!

                        // Hostile Secession is 20% likely if they defect
                        if rng.gen_bool(0.20) {
                            self.current_hostile_defection = true;
                        }
                    } else {
                        // Successful nationalization! (100 - A) likely
                        self.current_nationalization = true;
                    }
                }
            } else {
                // If defection has occurred, there is NO chance of Sovereign Nationalization.
                self.current_nationalization = false;
            }
        }

        // Calculate AI adoptions for the current *next* year
        // We use the run-specific current_ai_regulation_factor instead of policy's static factor
        self.white_collar_adoption = get_activation(
            self.year,
            policy.white_collar_ai_start_year,
            policy.white_collar_ai_saturation_years,
        );
        self.manual_labor_adoption = get_activation(
            self.year,
            policy.manual_labor_ai_start_year,
            policy.manual_labor_ai_saturation_years,
        );

        // 1. Production Phase
        // Earth growth is boosted by white collar AGI productivity and manual labor floor automation
        let ai_earth_growth_boost = policy.white_collar_gdp_impact_earth * self.white_collar_adoption * self.current_ai_regulation_factor;
        // Manual labor AI also adds a smaller boost on Earth’s base growth (automation on land)
        let earth_growth_base = 0.025 * (1.0 + ai_earth_growth_boost) * (1.0 + 0.15 * self.manual_labor_adoption * self.current_ai_regulation_factor); 
        self.earth_gdp *= 1.0 + earth_growth_base;
        self.earth_liquidity_pool *= 1.0 + (earth_growth_base * 0.8); // Central bank printing match

        // Space economy grows via automated capital compounding (von Neumann style amplification)
        // Manual labor AI (robotic space miners, autonomous infrastructure) dramatically expands growth
        let mut effective_subsidy = policy.state_subsidy_rate;
        if self.current_space_company_defection && self.current_hostile_defection {
            // Under hostile defection, Earth frantic state projects establish (doubled subsidy weight)
            effective_subsidy *= 2.0;
        }

        let space_ai_expansion = policy.manual_labor_scaling_space * self.manual_labor_adoption * self.current_ai_regulation_factor;
        let mut space_growth_rate = 0.22 * policy.open_market_freedom 
            * (1.0 + effective_subsidy * (1.0 + 2.0 * self.white_collar_adoption)) // AI boosts subsidy efficacy
            * (1.0 + space_ai_expansion);

        // Compromise bonus: If defected but NOT hostile, off-planet operations are even smoother because they face zero space-borne friction.
        if self.current_space_company_defection && !self.current_hostile_defection {
            space_growth_rate *= 1.15;
        }
        self.space_gdp *= 1.0 + space_growth_rate;

        // 2. Value Translation (Massless Cargo Exports)
        // Under hostile defection, trade exports are capped at 20% due to embargoes!
        let hostile_trade_block = if self.current_space_company_defection && self.current_hostile_defection {
            0.20 // Embargo blocks 80% of trade exports
        } else {
            1.0
        };
        let desired_exports_to_earth = self.space_gdp * 0.15 * hostile_trade_block; // 15% of space output is offered to Earth
        
        // LIQUIDITY CHECK: Earth cannot buy more than its circulating liquidity pool allows
        let actual_exports = if desired_exports_to_earth > (self.earth_liquidity_pool * 0.4) {
            self.liquidity_deadlock_triggered = true;
            self.earth_liquidity_pool * 0.4 // The Liquidity Trap ceiling
        } else {
            desired_exports_to_earth
        };

        // Transfer liquidity from Earth consumers to Space Corporate Accounts
        self.earth_liquidity_pool -= actual_exports;
        let gross_corporate_revenue = actual_exports;

        // 3. Geopolitical Taxation or Tariffs
        // If defected, this rate acts as a TARIFF. If not defected, it is a REPATRIATION TAX.
        let tax_taken = gross_corporate_revenue * policy.tax_tariff_rate;
        let net_repatriated_cash = gross_corporate_revenue - tax_taken;
        
        // Revenue from taxes/tariffs flows back into Earth's general public pool
        self.earth_liquidity_pool += tax_taken; 

        // Capital repatriation behaves differently under defection
        let repatriation_ratio = if self.current_space_company_defection {
            if self.current_hostile_defection {
                0.0 // Hostile defection means zero cash repatriated; kept off-planet
            } else {
                0.25 // Non-hostile compromise sends 25% to Earth platforms to avoid total sanctions
            }
        } else {
            1.0 // Fully law-abiding corporations repatriate 100% of net profits
        };
        
        let cash_repatriated = net_repatriated_cash * repatriation_ratio;
        self.corporate_cash_on_earth += cash_repatriated;

        // 4. Corporate Finance or Nationalization
        let mut dividend_paid = 0.0;

        if self.current_nationalization {
            // Earth government seizes all local corporate cash and routes it directly to citizens to fight deadlock
            let nationalized_cash = self.corporate_cash_on_earth;
            self.corporate_cash_on_earth = 0.0;
            self.earth_liquidity_pool += nationalized_cash;
            // Native shares do not get buybacks
        } else {
            // Pay Dividends according to selected policy
            match policy.dividend_policy {
                DividendPolicy::GovernmentMandated => {
                    dividend_paid = self.corporate_cash_on_earth * 0.50; // Forced 50% dividend payout
                }
                DividendPolicy::VoluntaryCorporate => {
                    if !self.current_space_company_defection || !self.current_hostile_defection {
                        dividend_paid = self.corporate_cash_on_earth * 0.15; // 15% voluntary dividend payout
                    }
                }
                DividendPolicy::NoDividends => {}
            }
            self.corporate_cash_on_earth -= dividend_paid;
            self.earth_liquidity_pool += dividend_paid;

            // Share Buybacks on remaining cash
            let buyback_capital = self.corporate_cash_on_earth * policy.buyback_utilization_rate;
            self.corporate_cash_on_earth -= buyback_capital;

            if buyback_capital > 0.0 {
                let spcx_allocation = buyback_capital * 0.65;
                let rklb_allocation = buyback_capital * 0.25;
                let lunr_allocation = buyback_capital * 0.10;

                // Buybacks shrink the float (shares outstanding), forcing share prices up mathematically
                let spcx_bought = (spcx_allocation / self.spcx_price).min(self.spcx_shares * 0.1).min(self.spcx_shares - 200_000.0);
                if spcx_bought > 0.0 {
                    self.spcx_shares -= spcx_bought;
                    self.spcx_price *= 1.0 + (spcx_allocation / (self.spcx_shares * self.spcx_price));
                }

                let rklb_bought = (rklb_allocation / self.rklb_price).min(self.rklb_shares * 0.1).min(self.rklb_shares - 1_000_000.0);
                if rklb_bought > 0.0 {
                    self.rklb_shares -= rklb_bought;
                    self.rklb_price *= 1.0 + (rklb_allocation / (self.rklb_shares * self.rklb_price));
                }

                let lunr_bought = (lunr_allocation / self.lunr_price).min(self.lunr_shares * 0.1).min(self.lunr_shares - 2_000_000.0);
                if lunr_bought > 0.0 {
                    self.lunr_shares -= lunr_bought;
                    self.lunr_price *= 1.0 + (lunr_allocation / (self.lunr_shares * self.lunr_price));
                }
            }
        }

        // Price compound logic
        if self.current_nationalization {
            // Nationalized shares peg to tiny, steady low-volatility growth
            self.spcx_price *= 1.0 + (earth_growth_base * 0.5);
            self.rklb_price *= 1.0 + (earth_growth_base * 0.5);
            self.lunr_price *= 1.0 + (earth_growth_base * 0.5);
        } else if self.current_space_company_defection && self.current_hostile_defection {
            // Hostile defection totally crashes Earth-registered shares as cosmic court claims are ignored!
            self.spcx_price *= 0.85; 
            self.rklb_price *= 0.85;
            self.lunr_price *= 0.85;
        } else {
            // Normal growth
            self.spcx_price *= 1.0 + (space_growth_rate * 0.4);
            self.rklb_price *= 1.0 + (space_growth_rate * 0.35);
            self.lunr_price *= 1.0 + (space_growth_rate * 0.3);
        }

        // Update AI ETF asset (AIVY) price
        let ai_tech_growth = (self.white_collar_adoption * 0.18) + (self.manual_labor_adoption * 0.14);
        let aivy_growth_rate = 0.03 + (ai_tech_growth * self.current_ai_regulation_factor) + (earth_growth_base * 0.3);
        self.aivy_price *= 1.0 + aivy_growth_rate;

        // 5. Index Balancing (SPY Morphing)
        let total_space_market_cap = (self.spcx_shares * self.spcx_price) + 
                                     (self.rklb_shares * self.rklb_price) + 
                                     (self.lunr_shares * self.lunr_price);
        
        let total_ai_shares = 10_000_000.0;
        let total_ai_market_cap = total_ai_shares * self.aivy_price;
        let total_earth_market_cap = (self.earth_gdp * 2.2) + total_ai_market_cap;
        
        self.spy_space_pct = total_space_market_cap / (total_earth_market_cap + total_space_market_cap);
        
        // SPY's returns are a blend of slow Earth growth, hyper-growth space additions, and high-performance AI growth
        let spy_earth_return = earth_growth_base * 1.5; // Premium for equity risk
        let spy_space_return = space_growth_rate * 0.8;
        let spy_ai_return = aivy_growth_rate * 0.95;

        let spy_ai_pct = total_ai_market_cap / (total_earth_market_cap + total_space_market_cap);
        let spy_traditional_pct = 1.0 - self.spy_space_pct - spy_ai_pct;

        let blended_spy_return = (spy_earth_return * spy_traditional_pct.max(0.0)) + 
                                 (spy_space_return * self.spy_space_pct) + 
                                 (spy_ai_return * spy_ai_pct);
        self.spy_price *= 1.0 + blended_spy_return;

        // Recycle some corporate cash back to consumer liquidity via dividends and wages
        if !self.liquidity_deadlock_triggered {
            self.earth_liquidity_pool += self.earth_gdp * 0.05;
        } else {
            // Under deadlock, recycling slows down dramatically because space assets aren't trickling down liquid cash to Earth consumption
            self.earth_liquidity_pool += self.earth_gdp * 0.005;
        }

        // Additive Inflation Calculation
        let money_growth = (self.earth_liquidity_pool - prev_liquidity) / prev_liquidity;
        let yearly_inf = 0.02 + money_growth - earth_growth_base;
        self.yearly_inflation = yearly_inf;
        self.price_index *= 1.0 + yearly_inf;
        self.inflation_history.push(yearly_inf);
    }
}

#[derive(Debug, Clone)]
pub struct IntervalReport {
    pub years_in: usize,
    pub year: usize,
    pub space_gdp: f64,
    pub space_gdp_adj: f64,
    pub earth_gdp: f64,
    pub earth_gdp_adj: f64,
    pub spy_price: f64,
    pub spy_price_adj: f64,
    pub spy_portfolio: f64,
    pub spy_portfolio_adj: f64,
    pub space_portfolio: f64,
    pub space_portfolio_adj: f64,
    pub ai_portfolio: f64,
    pub ai_portfolio_adj: f64,
    pub avg_yearly_inflation: f64,
}

#[derive(Debug, Clone)]
pub struct SimulationOutput {
    pub final_state: MarketState,
    pub spy_portfolio_yield: f64,
    pub space_portfolio_yield: f64,
    pub ai_portfolio_yield: f64,
    pub step_logs: String,
    pub interval_reports: Vec<IntervalReport>,
}

fn run_50_year_simulation(policy: &PolicyConfig) -> SimulationOutput {
    let mut state = MarketState::new();
    state.initialize_from_policy(policy);
    
    // Initial Tracked Positions (Allocating $100,000 baseline split for comparison)
    let init_spy_shares = 100_000.0 / state.spy_price;
    
    let init_spcx_shares = 50_000.0 / state.spcx_price;
    let init_rklb_shares = 30_000.0 / state.rklb_price;
    let init_lunr_shares = 20_000.0 / state.lunr_price;
    
    let init_aivy_shares = 100_000.0 / state.aivy_price;

    let mut step_logs = String::new();
    
    step_logs.push_str("========================================================================================================================\n");
    step_logs.push_str(&format!("SCENARIO SIMULATION REPORT: {}\n", policy.name));
    step_logs.push_str("========================================================================================================================\n");
    
    let div_policy_name = match policy.dividend_policy {
        DividendPolicy::GovernmentMandated => "GovernmentMandated (Forced 50%)",
        DividendPolicy::VoluntaryCorporate => "VoluntaryCorporate (15% Voluntary)",
        DividendPolicy::NoDividends => "NoDividends (0%)",
    };
    
    step_logs.push_str(&format!(
        "SETTINGS: Tax/Tariff Rate: {:.1}%, State R&D Subsidy: {:.1}%, Capital Freedom: {:.2}x\n",
        policy.tax_tariff_rate * 100.0, policy.state_subsidy_rate * 100.0, policy.open_market_freedom
    ));
    step_logs.push_str(&format!(
        "          Dividend Policy: {}, Buyback Utilization: {:.1}%\n",
        div_policy_name, policy.buyback_utilization_rate * 100.0
    ));
    step_logs.push_str(&format!(
        "          Space Defection? {} (Hostile? {}), Earth Nationalization? {}\n",
        if policy.space_company_defection { "YES" } else { "NO" },
        if policy.hostile_defection { "YES" } else { "NO / COMPROMISE" },
        if policy.nationalization { "YES" } else { "NO" }
    ));
    step_logs.push_str(&format!(
        "AI PARAMETERS: White-Collar Start: Year {}, Saturation: {}y, Productivity Boost: {:.1}x\n",
        policy.white_collar_ai_start_year, policy.white_collar_ai_saturation_years, policy.white_collar_gdp_impact_earth
    ));
    step_logs.push_str(&format!(
        "               Manual-Labor Start: Year {}, Saturation: {}y, Space Scale Boost: {:.1}x\n",
        policy.manual_labor_ai_start_year, policy.manual_labor_ai_saturation_years, policy.manual_labor_scaling_space
    ));
    step_logs.push_str(&format!(
        "               AI Regulation Factor: {:.2} (1.0 = Free/Open, 0.0 = Totally Restricted)\n",
        policy.ai_regulation_factor
    ));
    step_logs.push_str("------------------------------------------------------------------------------------------------------------------------\n");
    step_logs.push_str("Year | Space GDP | Earth GDP | Earth Liquidity | SPCX    | RKLB    | LUNR    | AIVY    | SPY     | SPY Space % | WC Adpt % | ML Adpt % | Portfolio SPY | Portfolio Space | Portfolio AI | Flags\n");
    step_logs.push_str("------------------------------------------------------------------------------------------------------------------------\n");

    let mut m_wc_reached = false;
    let mut m_ml_reached = false;
    let mut m_secession = false;
    let mut m_deadlock_warn = false;

    let mut interval_reports = Vec::new();
    let mut dummy_rng = rand::thread_rng();

    // Simulate year-by-year step of Solar System Economy
    for (year_idx, _year) in (2026..2076).enumerate() {
        state.step_stochastic(policy, &mut dummy_rng, false);
        
        let spy_yield = init_spy_shares * state.spy_price;
        let space_yield = (init_spcx_shares * state.spcx_price) + (init_rklb_shares * state.rklb_price) + (init_lunr_shares * state.lunr_price);
        let ai_yield = init_aivy_shares * state.aivy_price;

        let years_in = year_idx + 1;
        if years_in == 10 || years_in == 20 || years_in == 30 || years_in == 40 || years_in == 50 {
            let avg_inflation = if state.inflation_history.is_empty() {
                0.0
            } else {
                state.inflation_history.iter().sum::<f64>() / state.inflation_history.len() as f64
            };

            interval_reports.push(IntervalReport {
                years_in,
                year: state.year,
                space_gdp: state.space_gdp,
                space_gdp_adj: state.space_gdp / state.price_index,
                earth_gdp: state.earth_gdp,
                earth_gdp_adj: state.earth_gdp / state.price_index,
                spy_price: state.spy_price,
                spy_price_adj: state.spy_price / state.price_index,
                spy_portfolio: spy_yield,
                spy_portfolio_adj: spy_yield / state.price_index,
                space_portfolio: space_yield,
                space_portfolio_adj: space_yield / state.price_index,
                ai_portfolio: ai_yield,
                ai_portfolio_adj: ai_yield / state.price_index,
                avg_yearly_inflation: avg_inflation,
            });
        }

        let mut flags = Vec::new();
        
        // Dynamic Milestone Signalling & Validation
        if state.white_collar_adoption >= 0.99 && !m_wc_reached {
            m_wc_reached = true;
            flags.push("🤖 WC-AGI_SINGULARITY");
        }
        if state.manual_labor_adoption >= 0.99 && !m_ml_reached {
            m_ml_reached = true;
            flags.push("🏗️ ROBOTIC_AUTOMATION");
        }
        if state.space_gdp > state.earth_gdp && !m_secession {
            m_secession = true;
            flags.push("🚀 COSMIC_OVERTAKE");
        }
        if state.liquidity_deadlock_triggered && !m_deadlock_warn {
            m_deadlock_warn = true;
            flags.push("⚠️ LIQUIDITY_DEADLOCK");
        } else if state.liquidity_deadlock_triggered {
            flags.push("⚠️ DEADLOCKED");
        }

        let flag_str = if flags.is_empty() { "OK".to_string() } else { flags.join(", ") };

        step_logs.push_str(&format!(
            "{:<4} | ${:<9.2} | ${:<9.2} | ${:<15.2} | ${:<7.2} | ${:<7.2} | ${:<7.2} | ${:<7.2} | ${:<7.2} | {:<11.1}% | {:<9.1}% | {:<9.1}% | ${:<13.0} | ${:<15.0} | ${:<12.0} | {}\n",
            state.year,
            state.space_gdp,
            state.earth_gdp,
            state.earth_liquidity_pool,
            state.spcx_price,
            state.rklb_price,
            state.lunr_price,
            state.aivy_price,
            state.spy_price,
            state.spy_space_pct * 100.0,
            state.white_collar_adoption * 100.0,
            state.manual_labor_adoption * 100.0,
            spy_yield,
            space_yield,
            ai_yield,
            flag_str
        ));
    }

    step_logs.push_str("------------------------------------------------------------------------------------------------------------------------\n\n");

    SimulationOutput {
        final_state: state.clone(),
        spy_portfolio_yield: init_spy_shares * state.spy_price,
        space_portfolio_yield: (init_spcx_shares * state.spcx_price) + (init_rklb_shares * state.rklb_price) + (init_lunr_shares * state.lunr_price),
        ai_portfolio_yield: init_aivy_shares * state.aivy_price,
        step_logs,
        interval_reports,
    }
}

fn format_with_commas(val: f64) -> String {
    let s = format!("{:.2}", val);
    let parts: Vec<&str> = s.split('.').collect();
    let integer_part = parts[0];
    let decimal_part = parts[1];
    
    let mut result = String::new();
    let bytes = integer_part.as_bytes();
    let num_len = bytes.len();
    for (i, &byte) in bytes.iter().enumerate() {
        result.push(byte as char);
        if (num_len - i - 1) % 3 == 0 && i != num_len - 1 {
            result.push(',');
        }
    }
    result.push('.');
    result.push_str(decimal_part);
    result
}

// Struct to store asset prices over time in a run
#[derive(Debug, Clone)]
struct StochasticRun {
    spy_prices: Vec<f64>,
    space_prices: Vec<f64>,
    aivy_prices: Vec<f64>,
    price_indices: Vec<f64>,
    defection_occurred: bool,
    nationalization_occurred: bool,
    liquidity_deadlock_occurred: bool,
}

fn main() {
    let scenarios = vec![
        PolicyConfig {
            name: "Hyper-Capitalist / Free Space Pipeline (Voluntary Corporate Dividends)",
            tax_tariff_rate: 0.02,
            state_subsidy_rate: 0.05,
            open_market_freedom: 1.0,
            white_collar_ai_start_year: 2028,
            white_collar_ai_saturation_years: 4,
            white_collar_gdp_impact_earth: 0.80,
            manual_labor_ai_start_year: 2032,
            manual_labor_ai_saturation_years: 6,
            manual_labor_scaling_space: 1.50,
            ai_regulation_factor: 1.00,
            buyback_utilization_rate: 0.50,
            dividend_policy: DividendPolicy::VoluntaryCorporate,
            space_company_defection: false,
            hostile_defection: false,
            nationalization: false,
        },
        PolicyConfig {
            name: "Sovereign Compromise Pact (Cooperative Defection - Mandated Dividends)",
            tax_tariff_rate: 0.10,
            state_subsidy_rate: 0.05,
            open_market_freedom: 1.0,
            white_collar_ai_start_year: 2028,
            white_collar_ai_saturation_years: 4,
            white_collar_gdp_impact_earth: 0.80,
            manual_labor_ai_start_year: 2032,
            manual_labor_ai_saturation_years: 6,
            manual_labor_scaling_space: 1.50,
            ai_regulation_factor: 1.00,
            buyback_utilization_rate: 0.20,
            dividend_policy: DividendPolicy::GovernmentMandated,
            space_company_defection: false, 
            hostile_defection: false,
            nationalization: false,
        },
        PolicyConfig {
            name: "Universal Dividend Directive (Government Mandated Dividends - No Defection)",
            tax_tariff_rate: 0.05,
            state_subsidy_rate: 0.05,
            open_market_freedom: 1.0,
            white_collar_ai_start_year: 2028,
            white_collar_ai_saturation_years: 4,
            white_collar_gdp_impact_earth: 0.80,
            manual_labor_ai_start_year: 2032,
            manual_labor_ai_saturation_years: 6,
            manual_labor_scaling_space: 1.50,
            ai_regulation_factor: 1.00,
            buyback_utilization_rate: 0.30,
            dividend_policy: DividendPolicy::GovernmentMandated,
            space_company_defection: false,
            hostile_defection: false,
            nationalization: false,
        }
    ];

    println!("=========================================================================");
    println!("        SOLAR SYSTEM STOCHASTIC MONTE CARLO OPTIMIZATION ENGINE         ");
    println!("=========================================================================");
    println!("Initializing 5,000 simulations per policy regime with adaptive decadal rebalancing...");

    let num_runs = 5000;
    let mut rng = rand::thread_rng();

    for policy in &scenarios {
        let mut runs = Vec::with_capacity(num_runs);
        
        let mut defection_count = 0;
        let mut nationalization_count = 0;
        let mut deadlock_count = 0;

        for _run in 0..num_runs {
            let mut state = MarketState::new();
            state.initialize_from_policy(policy);

            let mut spy_price_history = vec![state.spy_price];
            let start_space_weighted = (0.5 * state.spcx_price) + (0.3 * state.rklb_price) + (0.2 * state.lunr_price);
            let mut space_price_history = vec![start_space_weighted];
            let mut aivy_price_history = vec![state.aivy_price];
            let mut price_indices = vec![state.price_index];

            for _year in 2026..2076 {
                state.step_stochastic(policy, &mut rng, true);

                spy_price_history.push(state.spy_price);
                let space_weighted = (0.5 * state.spcx_price) + (0.3 * state.rklb_price) + (0.2 * state.lunr_price);
                space_price_history.push(space_weighted);
                aivy_price_history.push(state.aivy_price);
                price_indices.push(state.price_index);
            }

            if state.current_space_company_defection { defection_count += 1; }
            if state.current_nationalization { nationalization_count += 1; }
            if state.liquidity_deadlock_triggered { deadlock_count += 1; }

            runs.push(StochasticRun {
                spy_prices: spy_price_history,
                space_prices: space_price_history,
                aivy_prices: aivy_price_history,
                price_indices,
                defection_occurred: state.current_space_company_defection,
                nationalization_occurred: state.current_nationalization,
                liquidity_deadlock_occurred: state.liquidity_deadlock_triggered,
            });
        }

        println!("\n=========================================================================");
        println!("REGIME TARGET: {}", policy.name);
        println!("=========================================================================");
        println!("  • Simulated Path Statistics:");
        println!("      - Space Defection Rate:             {:.1}%", (defection_count as f64 / num_runs as f64) * 100.0);
        println!("      - Sovereign Nationalization Rate:   {:.1}%", (nationalization_count as f64 / num_runs as f64) * 100.0);
        println!("      - Earth Liquidity Deadlock Rate:    {:.1}%", (deadlock_count as f64 / num_runs as f64) * 100.0);
        println!("\n  • Decadal Portfolio Optimization Engine (Risk vs. Reward):");

        // We optimize decade-by-decade, carrying capital forward.
        let mut candidate_weights = Vec::new();
        for i in 0..=10 {
            for j in 0..=(10 - i) {
                let k = 10 - i - j;
                candidate_weights.push((i as f64 / 10.0, j as f64 / 10.0, k as f64 / 10.0));
            }
        }

        let mut capital = 100_000.0;
        let mut real_capital = 100_000.0;

        for decade_idx in 0..5 {
            let start_year_offset = decade_idx * 10;
            let end_year_offset = (decade_idx + 1) * 10;
            let start_cal_year = 2026 + start_year_offset;
            let end_cal_year = 2026 + end_year_offset;
            
            let mut best_sharpe = -99999.0;
            let mut best_w = (1.0, 0.0, 0.0);
            let mut best_avg_ret = 0.0;
            let mut best_std_dev = 0.0;
            let mut best_alpha = 0.0;
            let mut best_beta = 0.0;

            let rf_rate = 0.02; // 2% annual risk-free rate

            for &(w_spy, w_space, w_ai) in &candidate_weights {
                let mut run_returns = Vec::with_capacity(num_runs);
                let mut run_spy_returns = Vec::with_capacity(num_runs);

                for run in &runs {
                    let spy_start = run.spy_prices[start_year_offset];
                    let spy_end = run.spy_prices[end_year_offset];
                    let spy_ret = (spy_end - spy_start) / spy_start;

                    let space_start = run.space_prices[start_year_offset];
                    let space_end = run.space_prices[end_year_offset];
                    let space_ret = (space_end - space_start) / space_start;

                    let ai_start = run.aivy_prices[start_year_offset];
                    let ai_end = run.aivy_prices[end_year_offset];
                    let ai_ret = (ai_end - ai_start) / ai_start;

                    let p_ret = (w_spy * spy_ret) + (w_space * space_ret) + (w_ai * ai_ret);
                    
                    let p_ann_ret = (1.0 + p_ret).powf(0.1) - 1.0;
                    let spy_ann_ret = (1.0 + spy_ret).powf(0.1) - 1.0;

                    run_returns.push(p_ann_ret);
                    run_spy_returns.push(spy_ann_ret);
                }

                let avg_p_ret = run_returns.iter().sum::<f64>() / num_runs as f64;
                let avg_m_ret = run_spy_returns.iter().sum::<f64>() / num_runs as f64;

                let var_p = run_returns.iter().map(|&r| (r - avg_p_ret).powi(2)).sum::<f64>() / (num_runs - 1) as f64;
                let std_dev_p = var_p.sqrt();

                let var_m = run_spy_returns.iter().map(|&r| (r - avg_m_ret).powi(2)).sum::<f64>() / (num_runs - 1) as f64;

                let mut cov_pm = 0.0;
                for idx in 0..num_runs {
                    cov_pm += (run_returns[idx] - avg_p_ret) * (run_spy_returns[idx] - avg_m_ret);
                }
                cov_pm /= (num_runs - 1) as f64;

                let beta = if var_m > 0.0 { cov_pm / var_m } else { 1.0 };
                let alpha = avg_p_ret - (rf_rate + beta * (avg_m_ret - rf_rate));

                let sharpe = if std_dev_p > 0.0 { (avg_p_ret - rf_rate) / std_dev_p } else { 0.0 };

                if sharpe > best_sharpe {
                    best_sharpe = sharpe;
                    best_w = (w_spy, w_space, w_ai);
                    best_avg_ret = avg_p_ret;
                    best_std_dev = std_dev_p;
                    best_alpha = alpha;
                    best_beta = beta;
                }
            }

            let mut inflation_ratios = Vec::with_capacity(num_runs);
            let mut nominal_growths = Vec::with_capacity(num_runs);
            for run in &runs {
                let p_decade_growth = (best_w.0 * (run.spy_prices[end_year_offset] / run.spy_prices[start_year_offset])) +
                                      (best_w.1 * (run.space_prices[end_year_offset] / run.space_prices[start_year_offset])) +
                                      (best_w.2 * (run.aivy_prices[end_year_offset] / run.aivy_prices[start_year_offset]));
                nominal_growths.push(p_decade_growth);
                
                let inf_decade = run.price_indices[end_year_offset] / run.price_indices[start_year_offset];
                inflation_ratios.push(inf_decade);
            }
            
            let avg_nominal_growth = nominal_growths.iter().sum::<f64>() / num_runs as f64;
            let avg_inflation_ratio = inflation_ratios.iter().sum::<f64>() / num_runs as f64;

            let prev_capital = capital;
            let prev_real = real_capital;
            capital *= avg_nominal_growth;
            real_capital *= avg_nominal_growth / avg_inflation_ratio;

            let avg_decade_inflation = (avg_inflation_ratio.powf(0.1) - 1.0) * 100.0;

            println!("    ▶ Decade {}: Years {}-{} (Base Year: {} -> Target Year: {})", decade_idx + 1, start_year_offset, end_year_offset, start_cal_year, end_cal_year);
            println!("        • Optimal Allocation Weights:    [ SPY: {:.0}%, Space: {:.0}%, AI: {:.0}% ]", best_w.0 * 100.0, best_w.1 * 100.0, best_w.2 * 100.0);
            println!("        • Performance Metrics (Yly Avg):   Return: {:>5.2}% | Volatility: {:>5.2}%", best_avg_ret * 100.0, best_std_dev * 100.0);
            println!("        • Risk-Adjusted Indicators:      Sharpe Ratio: {:.3} | Beta (β): {:.2} | Alpha (α): {:.2}%", best_sharpe, best_beta, best_alpha * 100.0);
            println!("        • Compounded Capital Evolution:  Nominal Portfolio: ${} -> ${}", format_with_commas(prev_capital).split('.').next().unwrap_or(""), format_with_commas(capital).split('.').next().unwrap_or(""));
            println!("                                         Real (Infl-Adj):   ${} -> ${}", format_with_commas(prev_real).split('.').next().unwrap_or(""), format_with_commas(real_capital).split('.').next().unwrap_or(""));
            println!("        • Environment Decadal Inflation: Average Annual Inflation Rate: {:.2}%", avg_decade_inflation);
            println!("    -------------------------------------------------------------------------------------");
        }
    }
}
