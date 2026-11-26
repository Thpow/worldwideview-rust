# eat2025 outlets

WorldWideView Rust data-source package for `arcgis.7bd30f463c08.l63`.

ArcGIS FeatureServer layer 'eat2025_outlets' from '2025 Eaton Debris Flow 40mmh 3D_WFL1'. Map showing probability of debris flow for 2025 Eaton fire burn scar area at 40mmh/1.57 inches per hour precipitation

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7bd30f463c0843598786e2d81e79cb5e
- Service: https://services1.arcgis.com/eGSDp8lpKe5izqVc/arcgis/rest/services/2025_Eaton_Debris_Flow_40mmh_3D_WFL1/FeatureServer
- Layer: `eat2025_outlets` (`esriGeometryPoint`)
- Owner: `dhutchinson_UCSDOnline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
