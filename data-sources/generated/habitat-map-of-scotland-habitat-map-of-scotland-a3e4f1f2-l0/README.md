# Habitat_Map_of_Scotland: Habitat Map of Scotland

WorldWideView Rust data-source package for `arcgis.a3e4f1f2eb2b.l0`.

ArcGIS FeatureServer layer 'Habitat Map of Scotland' from 'Habitat_Map_of_Scotland'. These data provide an initial release of combined NVC conversion data with data from the Saltmarsh survey, Sand Dune survey, Coastal Vegetated Shingle survey and extracts from the Native Woodland Survey. Different sources are referenced by the habmos_source field - NVC conversion data / Saltmarsh Survey 2013 / Sand Dune Vegetation Survey 2012 / Coa

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3e4f1f2eb2b481fa15c58d831b96250
- Service: https://services1.arcgis.com/LM9GyVFsughzHdbO/arcgis/rest/services/Habitat_Map_of_Scotland/FeatureServer
- Layer: `Habitat Map of Scotland` (`esriGeometryPolygon`)
- Owner: `SNH_Maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
