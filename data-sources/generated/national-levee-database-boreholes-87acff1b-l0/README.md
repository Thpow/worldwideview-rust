# National Levee Database — Boreholes

WorldWideView Rust data-source package for `arcgis.87acff1ba86c.l0`.

ArcGIS FeatureServer layer 'Boreholes' from 'National Levee Database'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Army Corps of Engineers, displays levees within the United States. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=87acff1ba86c40098b59472292de3d11
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NLD2_PUBLIC_v1/FeatureServer
- Layer: `Boreholes` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
