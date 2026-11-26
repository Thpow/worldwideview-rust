# Education: Education

WorldWideView Rust data-source package for `arcgis.70951fadbde8.l0`.

ArcGIS FeatureServer layer 'Education' from 'Education'. The Education layer contains schools of all types in Sarasota County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70951fadbde84707af9fa1adc474186b
- Service: https://ags3.scgov.net/server/rest/services/Hosted/Education/FeatureServer
- Layer: `Education` (`esriGeometryPoint`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
