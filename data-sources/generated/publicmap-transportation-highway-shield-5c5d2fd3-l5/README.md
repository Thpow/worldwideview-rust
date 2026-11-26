# PublicMap Transportation — Highway Shield

WorldWideView Rust data-source package for `arcgis.5c5d2fd3895e.l5`.

ArcGIS FeatureServer layer 'Highway Shield' from 'PublicMap_Transportation'. Provides publicly accessible transportation reference data including streets, road classifications, highways, railroads, and related transportation infrastructure. Designed to support public map applications, navigation reference, and community geographic awareness.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c5d2fd3895e4687a338704b42a191ac
- Service: https://gis.wacotx.gov/server/rest/services/PublicMap/PublicMap_Transportation/FeatureServer
- Layer: `Highway Shield` (`esriGeometryPoint`)
- Owner: `brittanyk@wacotx.gov_WacoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
