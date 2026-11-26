# National Wind Archive Shapefile Release — National Wind InjFat

WorldWideView Rust data-source package for `arcgis.9500d1f3276e.l105`.

ArcGIS FeatureServer layer 'National_Wind_InjFat' from 'National Wind Archive Shapefile Release'. A summary of severe weather statistics for thunderstorm wind gust reports across the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9500d1f3276e44bfa8346567c5ccd9e1
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/National_Wind_InjFat/FeatureServer
- Layer: `National_Wind_InjFat` (`esriGeometryPoint`)
- Owner: `christopher.stumpf_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
