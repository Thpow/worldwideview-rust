# DC COVID-19 Testing Sites — DCGov Testing Locations

WorldWideView Rust data-source package for `arcgis.531cce69336a.l0`.

ArcGIS FeatureServer layer 'DCGov_Testing_Locations' from 'DC COVID-19 Testing Sites'. COVID-19 testing sites in the District of Columbia. More information at https://coronavirus.dc.gov/testing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=531cce69336a4ba3ac0e67bfe419c16b
- Service: https://services.arcgis.com/neT9SoYxizqTHZPH/arcgis/rest/services/COVID_19_Testing_Locations_DB_WFL1_vw/FeatureServer
- Layer: `DCGov_Testing_Locations` (`esriGeometryPoint`)
- Owner: `Timothy.Hutchison@dc.gov_DCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
