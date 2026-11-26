# Warrants WayneCoPA

WorldWideView Rust data-source package for `arcgis.dbcdd6efa1be.l0`.

ArcGIS FeatureServer layer 'Warrants_WayneCoPA' from 'Warrants_WayneCoPA'. To provide a spatially referenced representation of historical land warrant boundaries in Wayne County, Pennsylvania, enabling GIS-based analysis of early land ownership patterns, survey history, and parcel evolution over time.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbcdd6efa1be495b9d3843c2945fee09
- Service: https://services1.arcgis.com/VMKRr2Ecl6EFwJpm/arcgis/rest/services/Warrants_WayneCoPA/FeatureServer
- Layer: `Warrants_WayneCoPA` (`esriGeometryPolygon`)
- Owner: `jzarnowski`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
