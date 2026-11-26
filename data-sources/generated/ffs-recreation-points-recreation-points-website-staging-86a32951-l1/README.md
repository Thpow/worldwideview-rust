# FFS Recreation Points — Recreation Points Website Staging

WorldWideView Rust data-source package for `arcgis.86a32951efe1.l1`.

ArcGIS FeatureServer layer 'Recreation_Points_Website_Staging' from 'FFS Recreation Points'. Points showing general recreation opportunities in Florida State Forest. Used on the FDACS / FFS web pages, web maps, and web apps. This dataset is not intended to show every campsite, kiosk, parking lot, etc. Just to generally show visitors what recreation opportunities are available on state forests. For more detailed recreation maps, see the PDF

- ArcGIS item: https://www.arcgis.com/home/item.html?id=86a32951efe142d09dd6d749d2b5c936
- Service: https://services3.arcgis.com/XYg2eF8UuxZVuVmF/arcgis/rest/services/FFS_Recreation_Points/FeatureServer
- Layer: `Recreation_Points_Website_Staging` (`esriGeometryPoint`)
- Owner: `OATS.GIS_FFSFM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
