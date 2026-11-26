# Closed

WorldWideView Rust data-source package for `arcgis.7a691d540c5f.l0`.

ArcGIS FeatureServer layer 'Closed' from 'ESSRP_Covid_19_Closures_04272020'. Developed recreation site closures related to the Covid-19 outbreak. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a691d540c5f4c44bd51296c708b5854
- Service: https://services7.arcgis.com/f7OwBgqAiLjK3YHc/arcgis/rest/services/ESSRP_Covid_19_Closures_04272020/FeatureServer
- Layer: `Closed` (`esriGeometryPolygon`)
- Owner: `MLTPA_Archive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
