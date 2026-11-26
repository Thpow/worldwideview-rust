# BlockGroup Data 100 Nautical Miles — BlockGroup Data 100Naut Final

WorldWideView Rust data-source package for `arcgis.8e5879619663.l0`.

ArcGIS FeatureServer layer 'BlockGroup_Data_100Naut_Final' from 'BlockGroup_Data_100NauticalMiles'. Block groups within 100 nautical miles (~115 miles) of the U.S. border or international water body. Source: Esri 2017 Updated Demographics

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e58796196634f9bac16b68c27a6876d
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/BlockGroup_Data_100NauticalMiles/FeatureServer
- Layer: `BlockGroup_Data_100Naut_Final` (`esriGeometryPolygon`)
- Owner: `CVaillancourt_EsriMedia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
