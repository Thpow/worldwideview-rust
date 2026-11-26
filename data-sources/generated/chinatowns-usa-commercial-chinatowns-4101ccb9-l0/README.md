# Chinatowns USA — Commercial Chinatowns

WorldWideView Rust data-source package for `arcgis.4101ccb9ee07.l0`.

ArcGIS FeatureServer layer 'Commercial_Chinatowns' from 'Chinatowns USA'. A feature layer depicting Chinatowns throughout the United States. The Chinatowns are divided into 4 categories: Traditional, Revitalized, Satellite and Commercial.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4101ccb9ee0747a78126c3f94145815b
- Service: https://services3.arcgis.com/8mRVhBBtAu5eqZUu/arcgis/rest/services/ChinatownMapUSA_WFL1/FeatureServer
- Layer: `Commercial_Chinatowns` (`esriGeometryPoint`)
- Owner: `admin_nthp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
