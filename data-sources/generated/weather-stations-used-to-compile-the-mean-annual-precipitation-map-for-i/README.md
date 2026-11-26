# Weather Stations Used to Compile the Mean Annual Precipitation Map for Idaho — Weather Stations

WorldWideView Rust data-source package for `arcgis.255e34e3e1ac.l0`.

ArcGIS FeatureServer layer 'Weather Stations' from 'Weather Stations Used to Compile the Mean Annual Precipitation Map for Idaho'. These data are intended to show the general distribution of weather stations throughout in Idaho that were used to compile the mean annual precipitation map for Idaho created by Idaho Climate Services. The latitude/longitude coordinates used to create this shapfile are in "degree-minutes"--there was no "seconds" value. Therefore, these point locati

- ArcGIS item: https://www.arcgis.com/home/item.html?id=255e34e3e1ac4cd584f6821358856c52
- Service: https://services.arcgis.com/WLhB60Nqwp4NnHz3/arcgis/rest/services/weatstns_id_ics/FeatureServer
- Layer: `Weather Stations` (`esriGeometryPoint`)
- Owner: `University_of_Idaho_Library`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
