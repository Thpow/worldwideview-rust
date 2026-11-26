# Wildfire Smoke Exposure

WorldWideView Rust data-source package for `arcgis.f2fb7086f744.l0`.

ArcGIS FeatureServer layer 'Wildfire Smoke Exposure' from 'Wildfire Smoke Exposure'. This layer, also referred to as a measure on the Environmental Health Disparities (EHD) Map, looks at how many smoky days there were and how bad smoke pollution was to create a score of wildfire smoke exposure. Each census tract is assigned a rank from 1 to 10 that indicates how the tract compares with other tracts, where 1 is the least impacted an

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2fb7086f74448479bdf287313300738
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/WildfireSmokeExposureV3/FeatureServer
- Layer: `Wildfire Smoke Exposure` (`esriGeometryPolygon`)
- Owner: `Shelby.Bradford@doh.wa.gov_WADOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
