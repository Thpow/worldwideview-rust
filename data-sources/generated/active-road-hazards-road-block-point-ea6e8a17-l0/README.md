# Active Road Hazards — Road Block Point

WorldWideView Rust data-source package for `arcgis.ea6e8a170cbd.l0`.

ArcGIS FeatureServer layer 'Road Block Point' from 'Active Road Hazards'. This dataset provides information on active road blocks and closures within Montgomery County. Road blocks and closures are temporary restrictions placed on roadways due to construction, maintenance, emergencies, or special events, and this filtered view focuses specifically on active road block points.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea6e8a170cbd4350bb7e012c8560ac8a
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/Road_Block_Point_Active/FeatureServer
- Layer: `Road Block Point` (`esriGeometryPoint`)
- Owner: `GIS.Data_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
