# Ukraine Populated Places — hotosm ukr populated places points

WorldWideView Rust data-source package for `arcgis.16190c5163c7.l0`.

ArcGIS FeatureServer layer 'hotosm_ukr_populated_places_points' from 'Ukraine Populated Places'. Populated places in Ukraine from the Humanitarian OpenStreetMap Team and Humanitarian Data Exchange.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=16190c5163c74621b6c237ffcb855e18
- Service: https://services6.arcgis.com/ShS5lxe02g5rZbkL/arcgis/rest/services/Ukraine_Populated_Places/FeatureServer
- Layer: `hotosm_ukr_populated_places_points` (`esriGeometryPoint`)
- Owner: `gissal_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
