# Town: City_Town

WorldWideView Rust data-source package for `arcgis.cfedd17c42cc.l0`.

ArcGIS FeatureServer layer 'City_Town' from 'Town'. The City/Town Layer created for Guyana is a geospatial dataset that outlines the boundaries and features of the 11urban centers within the country. This layer provides a detailed view of the urban areas. Population is included for some areas. This data was compiled using data from Guyana Statistics Bureau. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cfedd17c42cc4562adbf17b02318c7b2
- Service: https://services5.arcgis.com/Rh3p6jlaIKVa2VfP/arcgis/rest/services/CityorTown/FeatureServer
- Layer: `City_Town` (`esriGeometryPolygon`)
- Owner: `oneilkab_ENetGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
