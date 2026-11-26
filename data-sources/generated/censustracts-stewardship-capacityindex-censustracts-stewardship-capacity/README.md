# Census Tracts Stewardship Capacity Index

WorldWideView Rust data-source package for `arcgis.81a984243ab2.l0`.

ArcGIS FeatureServer layer 'CensusTracts_Stewardship_CapacityIndex' from 'CensusTracts_Stewardship_CapacityIndex'. CensusTracts_Stewardship_CapacityIndex shows how the level of stewardship reported by the survey varies across the landscape. The Capacity Index by Census Tract aggregates three important metrics of stewardship: the number of turfs that overlap the census tract, the number of staff who work for those organizations, and the number of network connect

- ArcGIS item: https://www.arcgis.com/home/item.html?id=81a984243ab247dfb5e0651a6225311c
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/CensusTracts_Stewardship_CapacityIndex/FeatureServer
- Layer: `CensusTracts_Stewardship_CapacityIndex` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
