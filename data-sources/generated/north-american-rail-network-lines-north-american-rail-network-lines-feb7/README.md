# North American Rail Network Lines: North American Rail Network Lines

WorldWideView Rust data-source package for `arcgis.feb7060cb7ba.l0`.

ArcGIS FeatureServer layer 'North American Rail Network Lines' from 'North American Rail Network Lines'. This Bureau of Transportation Statistics (BTS) feature layer, utilizing National Geospatial Data Asset (NGDA) data, displays North America's railway system. This layer is using a current federal service as its source.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=feb7060cb7ba49ba94e53651fec963b9
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer
- Layer: `North American Rail Network Lines` (`esriGeometryPolyline`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
