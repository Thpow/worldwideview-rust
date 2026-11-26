# Lifeline Communications USA — County Master

WorldWideView Rust data-source package for `arcgis.6c2af43cf859.l1`.

ArcGIS FeatureServer layer 'CountyMaster' from 'LifelineCommunications_USA'. dataset contains info on # of cell towers, psaps, microwave service towers, AM transmission towers. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6c2af43cf85940ea8eb1d9f465ac349a
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/LifelineCommunications_USA/FeatureServer
- Layer: `CountyMaster` (`esriGeometryPolygon`)
- Owner: `FEMA_MAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
