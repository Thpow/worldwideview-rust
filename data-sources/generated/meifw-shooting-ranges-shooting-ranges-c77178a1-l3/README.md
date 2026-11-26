# MEIFW Shooting Ranges

WorldWideView Rust data-source package for `arcgis.c77178a15081.l3`.

ArcGIS FeatureServer layer 'Shooting Ranges' from 'MEIFW Shooting Ranges'. Locations of shooting ranges with information on services offered

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c77178a15081451d94867a1a87db3904
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/MEIFW_Shooting_Ranges/FeatureServer
- Layer: `Shooting Ranges` (`esriGeometryPoint`)
- Owner: `Jason.Czapiga@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
