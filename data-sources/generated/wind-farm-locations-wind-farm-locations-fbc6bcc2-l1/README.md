# Wind Farm Locations

WorldWideView Rust data-source package for `arcgis.fbc6bcc29f28.l1`.

ArcGIS FeatureServer layer 'Wind Farm Locations' from 'Wind Farm Locations'. Locations of existing wind farms, sourced from University of Minnesota.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fbc6bcc29f28491a9f14dc3d7443b483
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/Wind_Farm_Locations/FeatureServer
- Layer: `Wind Farm Locations` (`esriGeometryPoint`)
- Owner: `smannis1_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
