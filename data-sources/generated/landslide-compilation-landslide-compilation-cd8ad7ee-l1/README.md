# Landslide Compilation

WorldWideView Rust data-source package for `arcgis.cd8ad7eed089.l1`.

ArcGIS FeatureServer layer 'Landslide Compilation' from 'Landslide Compilation'. These data were produced to provide attribute and spatial information on landslides in Washington State. This data is non-regulatory and is intended for informational purposes. It may not be suitable for legal, engineering, forestry, or surveying purposes; but it is intended to assist planners, homeowners, regulators, and others by identifying area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd8ad7eed0894ac5975729911e9b7805
- Service: https://services.arcgis.com/FvF9MZKp3JWPrSkg/arcgis/rest/services/Landslide_Compilation/FeatureServer
- Layer: `Landslide Compilation` (`esriGeometryPolygon`)
- Owner: `jb2786@byu.edu_byu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
