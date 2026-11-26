# Land Supply Layers — 2021 Housing Land Supply GIS Merged

WorldWideView Rust data-source package for `arcgis.fcaffacc57bf.l0`.

ArcGIS FeatureServer layer '2021 Housing Land Supply GIS Merged' from 'Land Supply Layers'. Identified land supply for Greater Manchester. There are three types of existing land supply: housing; industrial and warehousing; and offices. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fcaffacc57bf46bca8e2f8233f9cd0c4
- Service: https://services-eu1.arcgis.com/TSkUZPV4pvisWowL/arcgis/rest/services/MGM_Rebuild_Land_Supply/FeatureServer
- Layer: `2021 Housing Land Supply GIS Merged` (`esriGeometryPolygon`)
- Owner: `miles.mccrave_GMCombined`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
