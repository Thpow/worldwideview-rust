# Evacuation Zones public — EM Evacuation Zones

WorldWideView Rust data-source package for `arcgis.6faaaad98338.l0`.

ArcGIS FeatureServer layer 'EM_EvacuationZones' from 'Evacuation Zones public'. This is the evacuation zone layer that is used for the evacuation zone web map which is the base for most of the web applications. This layer has a relationship class with centroids in order to utilize the zone look up tool. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6faaaad98338467f943aff2cd2268b03
- Service: https://services3.arcgis.com/PBz5hDp35DPCX9Xs/arcgis/rest/services/Evacuation_Zones_public/FeatureServer
- Layer: `EM_EvacuationZones` (`esriGeometryPolygon`)
- Owner: `GoodmanM@stlouiscountymn.gov_slcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
