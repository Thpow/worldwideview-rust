# Population Exposure — Population exposed to selection

WorldWideView Rust data-source package for `arcgis.4a555a865f10.l0`.

ArcGIS FeatureServer layer 'Population exposed to selection' from 'Population Exposure'. Layer of the percentage of total county people who live, work, or pass through a California volcanic hazard zone on a daily basis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a555a865f1047f8ab1c4b9a51e679c9
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Population_Exposure/FeatureServer
- Layer: `Population exposed to selection` (`esriGeometryPolygon`)
- Owner: `jpeters@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
