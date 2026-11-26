# USDM 20020910 M

WorldWideView Rust data-source package for `arcgis.65f426914079.l0`.

ArcGIS FeatureServer layer 'USDM_20020910_M' from 'USDM_20020910_M'. U.S. Drought monitor map for a peak drought event in Maine.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65f4269140794900b731a26718e1abb7
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/USDM_20020910_M/FeatureServer
- Layer: `USDM_20020910_M` (`esriGeometryPolygon`)
- Owner: `Paul.Styslinger@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
