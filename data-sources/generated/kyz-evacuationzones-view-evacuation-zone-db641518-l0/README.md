# KYZ Evacuation Zones view — Evacuation Zone

WorldWideView Rust data-source package for `arcgis.db64151834cb.l0`.

ArcGIS FeatureServer layer 'Evacuation_Zone' from 'KYZ_EvacuationZones_view'. This layer is the hosted view of the evacuation zones directly in the Know Your Zone Production Web Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db64151834cb403ea5ce39ea600dedba
- Service: https://services.arcgis.com/f5HgUpxURgEzTccH/arcgis/rest/services/KYZ_EvacuationZones_view/FeatureServer
- Layer: `Evacuation_Zone` (`esriGeometryPolygon`)
- Owner: `bts103145@bts.pinellas.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
