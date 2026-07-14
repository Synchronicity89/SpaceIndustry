# Simulation of Space Industry Revolution

A stochastic system-dynamics Monte Carlo simulation of the Solar System Economy (2026 - 2076) coded in Rust. This model studies how Earth's economy integrates with expanding off-planet space automation, dynamic geopolitical events, and AGI adoption timelines.

---

## 1. Core Mechanics & Architecture

### Stochastic Event Cascades (Sigmoidal Dynamic Triggers)
This platform implements dynamic event probabilities that mutate and cascade throughout each simulation path:
* **The High Ground Advantage**: When governments try to nationalize off-planet infrastructure, the risk of a retaliatory corporate secession (defection) is modeled using a sigmoid threshold:
  $$\text{Defection Probability } P(A) = \frac{1}{1 + e^{-4(\text{Space GDP} / \text{Earth GDP} - 1.0)}}$$
  If the space economy dwarfs Earth's, defection succeeds and nationalization are permanently disabled.
* **Militant Secession vs. Cooperative Compromise**: Failed nationalizations trigger an off-planet secession, which carries a $20\%$ chance of starting as an active hostile embargo. This hostile status naturally cools down into trade cooperation after exactly 10 years of friction.
* **FOMO Regulation Shifts**: Governments may regulate AI severely (5% chance), which increases off-planet defection risks. However, nations face a strong deregulation pressure (25% chance) as they struggle to maintain industrial productivity against competitors.

---

## 2. Decadal Portfolio Optimization Engine

The simulation runs a **5,000-run Monte Carlo Optimization** per scenario. Every 10 years, the engine executes a multi-asset grid search to find the optimal allocation weights between **SPY**, **Space Sectors**, and **AI Assets** that maximize the risk-adjusted **Sharpe Ratio** ($R_f = 2.0\%$).

### Statistical Baseline Metrics Represented:
* **Sharpe Ratio**: Excess return per unit of standard deviation (volatility).
* **Beta ($\beta$)**: Active market sensitivity relative to the nominal SPY index.
* **Alpha ($\alpha$)**: Excess annual portfolio return generated over SPY CAPM expectations.

---

## 3. Quantitative Monte Carlo Conclusions (5,000 Runs)

Through millions of simulation paths, several core investment conclusions emerge:

### Sector Annualized Growth Rates (50-Year CAGR)
Across the baseline scenarios, the pure sectors generate these median **nominal annualized growth rates**:
* **Space Sector (SPCX/RKLB/LUNR)**: **18.72%** (Driven by hyper-compounding robofacturing loops).
* **AI Sector (AIVY)**: **17.84%** (Fueled by aggressive white-collar and manual labor adoption).
* **Terrestrial Benchmarks (SPY)**: **12.18%** (Boosted heavily in the mid-decades by AI adoption, but slowed initially by central-bank liquidity ceilings).

### Decadal Capital Evolution Summary
Starting with a **$100,000 baseline investment**, investors see substantial nominal and real compounding across each 10-year leg:

1. **Decade 1: Years 0–10 (2026 - 2036)**
   * **Optimal Allocation**: **70% SPY / 30% Space / 0% AI**
   * **Nominal Portfolio Portfolio Evolution**: **$100,000 $\rightarrow$ $422,980**
   * **Sharpe / Alpha**: Sharpe: **7.520** | Alpha: **+1.00%**
   * **Economics**: High initial inflation ($11.53\%$) as planetary infrastructure investments spike. 
2. **Decade 2: Years 10–20 (2036 - 2046)**
   * **Optimal Allocation**: **100% SPY / 0% Space / 0% AI**
   * **Nominal Portfolio Portfolio Evolution**: **$422,980 $\rightarrow$ $7,345,461**
   * **Sharpe / Alpha**: Sharpe: **6.096** | Alpha: **0.00%**
   * **Economics**: Dynamic deflation sets in (Average: $-2.95\%$) as AGI integration hits 100% adoption, boosting SPY's nominal index value dramatically.
3. **Decade 3: Years 20–30 (2046 - 2056)**
   * **Optimal Allocation**: **90% SPY / 10% Space / 0% AI**
   * **Nominal Portfolio Portfolio Evolution**: **$7,345,461 $\rightarrow$ $115,836,972**
   * **Sharpe / Alpha**: Sharpe: **5.559** | Alpha: **+0.21%**
   * **Economics**: Intense global deflation (averaging **$-21.42\%$**) occurs as off-planet energy beams and digital IP imports saturate Earth markets, leading to massive real purchasing power expansion.
4. **Decade 4: Years 30–40 (2056 - 2066)**
   * **Optimal Allocation**: **40% SPY / 60% Space / 0% AI**
   * **Nominal Portfolio Portfolio Evolution**: **$115,836,972 $\rightarrow$ $1,496,308,011**
   * **Sharpe / Alpha**: Sharpe: **6.173** | Alpha: **+4.14%**
   * **Economics**: Deep space trade recovers; investors allocate heavily off-planet to capture the massive productivity returns.
5. **Decade 5: Years 40–50 (2066 - 2076)**
   * **Optimal Allocation**: **0% SPY / 100% Space / 0% AI**
   * **Nominal Portfolio Portfolio Evolution**: **$1,496,308,011 $\rightarrow$ $16,607,448,358**
   * **Sharpe / Alpha**: Sharpe: **7.831** | Alpha: **+8.73%**
   * **Economics**: Earth's local liquidity trap forces pure Space as the dominant asset class, unlocking maximum portfolio compounding away from terrestrial regulatory controls.
