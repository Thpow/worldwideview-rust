# U.S. Climate and Coastal Inundation Projections by Geography — Counties

WorldWideView Rust data-source package for `arcgis.2b1163cd81a7.l0`.

ArcGIS FeatureServer layer 'Counties' from 'U.S. Climate and Coastal Inundation Projections by Geography'. This layer provides summaries of climate and sea level rise impacts for counties, census tracts, and American Indian/Alaska Native/Native Hawaiian areas. It is used in the Climate Mapping Resilience and Adaptation (CMRA) portal. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b1163cd81a74796b22c4d596b5d6cce
- Service: https://services3.arcgis.com/0Fs3HcaFfvzXvm7w/arcgis/rest/services/Climate_Mapping_Resilience_and_Adaptation_(CMRA)_Climate_and_Coastal_Inundation_Projections/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `maps_nationalclimate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
