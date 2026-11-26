# Water Quality Buffer Review Areas

WorldWideView Rust data-source package for `arcgis.26b8e5a2f01a.l0`.

ArcGIS FeatureServer layer 'Water Quality Buffer Review Areas' from 'Water Quality Buffer Review Areas'. This is a dataset representing the Water Quality Buffer Review area, and the Reviewer assigned to each area. The data is used to identify which reviewer is responsible for reviewing Applications for Water Quality Buffer Disturbance for land disturbance in certain areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=26b8e5a2f01a4db6a383490b3a49a5c1
- Service: https://services.arcgis.com/9Nl857LBlQVyzq54/arcgis/rest/services/Water_Quality_Buffer_Review_Areas/FeatureServer
- Layer: `Water Quality Buffer Review Areas` (`esriGeometryPolygon`)
- Owner: `Thomas.Ricard@CharlotteNC.gov_charlotte`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
