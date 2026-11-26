# 20140428 April Tornado Outbreak (Mississippi) — Mississippi Tornadoes 20140429

WorldWideView Rust data-source package for `arcgis.e24ff04937e5.l0`.

ArcGIS FeatureServer layer 'Mississippi_Tornadoes_20140429' from '20140428 April Tornado Outbreak (Mississippi)'. This map displays all of the tornado swaths available as of last time saved. We merged all of the individual swaths for analysis purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e24ff04937e54231a0e2de7a200be266
- Service: https://services.arcgis.com/DO4gTjwJVIJ7O9Ca/arcgis/rest/services/April_2014_Tornado_Outbreak_Mississippi/FeatureServer
- Layer: `Mississippi_Tornadoes_20140429` (`esriGeometryPolygon`)
- Owner: `archiveDRP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
