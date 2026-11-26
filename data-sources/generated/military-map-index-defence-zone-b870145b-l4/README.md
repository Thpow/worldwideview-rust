# Military Map Index — Defence Zone

WorldWideView Rust data-source package for `arcgis.b870145b7844.l4`.

ArcGIS FeatureServer layer 'Defence_Zone' from 'Military Map Index'. 1 and 4 Mile Military Map Indexes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b870145b784443228e791b2064f69b4b
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/Military_Map_Index_14022023_gdb_downloadfrAGOL/FeatureServer
- Layer: `Defence_Zone` (`esriGeometryPolyline`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
