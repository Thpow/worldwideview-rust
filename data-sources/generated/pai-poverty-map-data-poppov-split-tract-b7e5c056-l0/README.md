# PAI Poverty Map Data — poppov split tract

WorldWideView Rust data-source package for `arcgis.b7e5c0563178.l0`.

ArcGIS FeatureServer layer 'poppov_split_tract' from 'PAI Poverty Map Data'. Population and Poverty estimates by age, race/ethnicity, gender, and poverty level at multiple geographic levels. Created for the CEO Poverty Alleviation Initiative (PAI) State of Poverty Dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7e5c05631784fbfa92bafcb33fb9bad
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/PAI_Poverty_Map_Data_Latest/FeatureServer
- Layer: `poppov_split_tract` (`esriGeometryPolygon`)
- Owner: `RGraham@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
