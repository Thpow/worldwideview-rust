# SDG POI Emergency Services View NEW — SDG Pointof Interest All

WorldWideView Rust data-source package for `arcgis.b79682bd8445.l0`.

ArcGIS FeatureServer layer 'SDG_PointofInterest_All' from 'SDG_POI_EmergencyServicesViewNEW'. Points of Interest within the United Counties of Stormont, Dundas & Glengarry containing emergency services including ambulance bays, fire stations, hospitals and police (OPP). Updated as needed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b79682bd84454bf2b2c2fcd34c31736b
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/SDG_POI_EmergencyServicesView/FeatureServer
- Layer: `SDG_PointofInterest_All` (`esriGeometryPoint`)
- Owner: `agaudet_SDG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
