# Air Quality Boundary

WorldWideView Rust data-source package for `arcgis.89948dae96b2.l0`.

ArcGIS FeatureServer layer 'Air Quality Boundary' from 'Air Quality Boundary'. Air Quality Boundary as defined by Mike Zopf, 01/26/2011. Boundary does not extend south into Stagecoach as previous layers suggested and follows the section line on the south boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89948dae96b2417ca72d329f60be7978
- Service: https://services6.arcgis.com/VxFGFP4XeHMTNgVs/arcgis/rest/services/Air_Quality_Boundary/FeatureServer
- Layer: `Air Quality Boundary` (`esriGeometryPolygon`)
- Owner: `RouttGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
