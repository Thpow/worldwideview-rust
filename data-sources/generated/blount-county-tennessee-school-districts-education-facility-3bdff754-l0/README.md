# Blount County Tennessee School Districts — Education Facility

WorldWideView Rust data-source package for `arcgis.3bdff754a309.l0`.

ArcGIS FeatureServer layer 'Education Facility' from 'Blount County Tennessee School Districts'. A county wide representation of the school attendance boundaries for the 3 school districts within Blount County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3bdff754a30944ce965f22976e261441
- Service: https://services3.arcgis.com/NIOS5f3vobGvnGtD/arcgis/rest/services/SchoolDistricts_AGOL/FeatureServer
- Layer: `Education Facility` (`esriGeometryPoint`)
- Owner: `blountGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
