# Teaching Garden

WorldWideView Rust data-source package for `arcgis.235fe5012ba2.l71`.

ArcGIS FeatureServer layer 'Teaching Garden' from 'Teaching Garden'. The "Teaching Garden" is a test site and community teaching tool for native forest restoration efforts within the Kula Fire burn scar from the August 8m 2023 fire. The Kula Community Watershed Alliance (KCWA) hosts Kokua (volunteer) days to plant native species. The plants are monitored to understand how the land in this area responds. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=235fe5012ba24a68ad2909b4352334d0
- Service: https://services8.arcgis.com/u11lSaIW3mPbwWsw/arcgis/rest/services/Teaching_Garden/FeatureServer
- Layer: `Teaching Garden` (`esriGeometryPolygon`)
- Owner: `kcwa_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
