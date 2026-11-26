# United States Power Plants B — watercooled

WorldWideView Rust data-source package for `arcgis.79611beb6d35.l0`.

ArcGIS FeatureServer layer 'watercooled' from 'United States Power Plants B'. This feature layer provides point data for the location of select types of power plants (Biomass, Coal, Hydroelectric, Natural Gas, Nuclear, Petroleum, Other/Undefined) in the United States. The data was obtained from the United States Department of Energy (DOE) Energy Information Agency (EIA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79611beb6d354b16b89596f64e48ff39
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/watercooled/FeatureServer
- Layer: `watercooled` (`esriGeometryPoint`)
- Owner: `ncei_nidis_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
