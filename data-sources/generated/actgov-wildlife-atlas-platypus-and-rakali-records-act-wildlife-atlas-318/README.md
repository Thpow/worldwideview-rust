# ACTGOV Wildlife Atlas Platypus and Rakali Records — ACT Wildlife Atlas

WorldWideView Rust data-source package for `arcgis.3185b7213016.l0`.

ArcGIS FeatureServer layer 'ACT Wildlife Atlas' from 'ACTGOV Wildlife Atlas Platypus and Rakali Records'. The ACT Wildlife Atlas is an authoritative database of wildlife occurrence records (flora and fauna) in the ACT. This view is of all open-source platypus and rakali records in the ACT.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3185b72130164f879aa896cdf1ad66a0
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACTGOV_Wildlife_Atlas_Platypus_and_Rakali_view/FeatureServer
- Layer: `ACT Wildlife Atlas` (`esriGeometryPoint`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
