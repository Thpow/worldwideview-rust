# Chlorophyll-a (chl-a) Concentration Maps derived from XGBoost Model

WorldWideView Rust data-source package for `arcgis.4b314d2b9038.l0`.

ArcGIS FeatureServer layer 'h8_chla_xgboost_manilabay_20210622_0800' from 'Chlorophyll-a (chl-a) Concentration Maps derived from XGBoost Model'. Chlorophyll-a (chl-a) maps are used to measure the abundance of phytoplankton and biomass in coastal environments. It indicates the status of water quality wherein a high concentration of chl-a corresponds to low water quality, and vice-versa.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b314d2b90384dd7bab740c08dcb371f
- Service: https://services3.arcgis.com/PDfv0I40sqpcaZxV/arcgis/rest/services/Chlorophyll-a_(chl-a)_Concentration_Maps_derived_from_XGBoost_Model/FeatureServer
- Layer: `h8_chla_xgboost_manilabay_20210622_0800` (`esriGeometryPolygon`)
- Owner: `acblanco@up.edu.ph_upsystem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
