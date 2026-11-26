# Stormtide Data Notes Polygons — Limited Data Reliability - 5% AEP Stormtide

WorldWideView Rust data-source package for `arcgis.b9c86222e9f3.l0`.

ArcGIS FeatureServer layer 'Limited Data Reliability - 5% AEP Stormtide' from 'Stormtide_Data_Notes_Polygons'. Storm tide data notes, use in conjunction with Moreton Bay's Storm tide overlay.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b9c86222e9f34175919ed8ceaf042a81
- Service: https://services-ap1.arcgis.com/152ojN3Ts9H3cdtl/arcgis/rest/services/Stormtide_Data_Notes_Polygons/FeatureServer
- Layer: `Limited Data Reliability - 5% AEP Stormtide` (`esriGeometryPolygon`)
- Owner: `moretonbaygis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
