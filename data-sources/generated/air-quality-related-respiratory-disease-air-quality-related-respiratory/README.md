# Air Quality-Related Respiratory Disease

WorldWideView Rust data-source package for `arcgis.fcd045e3909e.l0`.

ArcGIS FeatureServer layer 'Air Quality Related Respiratory Disease' from 'Air Quality-Related Respiratory Disease'. This layer, also referred to as a measure on the Environmental Health Disparities (EHD) Map, shows emergency department visits for respiratory diseases that are associated with air pollution. Each census tract is assigned a rank from 1 to 10 that indicates how the tract compares with other tracts, where 1 is the least impacted and 10 is the most im

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fcd045e3909e46888ecffd14369132e4
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/AirQualityRelatedRespiratoryDiseaseV3/FeatureServer
- Layer: `Air Quality Related Respiratory Disease` (`esriGeometryPolygon`)
- Owner: `Shelby.Bradford@doh.wa.gov_WADOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
