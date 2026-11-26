# CalOES California Webcams — Camera Locations

WorldWideView Rust data-source package for `arcgis.5b4040338d70.l0`.

ArcGIS FeatureServer layer 'Camera Locations' from 'CalOES California Webcams'. The CalOES California Webcams is a project to consolidate internet webcams that Cal OES might find useful during an incident.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b4040338d704693994d5682ab2747c5
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CalOES_California_Webcams/FeatureServer
- Layer: `Camera Locations` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
