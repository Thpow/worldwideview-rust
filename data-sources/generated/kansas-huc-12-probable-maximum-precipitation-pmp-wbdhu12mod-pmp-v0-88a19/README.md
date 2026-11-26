# Kansas HUC-12 Probable Maximum Precipitation (PMP) — WBDHU12mod pmp

WorldWideView Rust data-source package for `arcgis.88a19fcf007a.l0`.

ArcGIS FeatureServer layer 'WBDHU12mod_pmp_v0' from 'Kansas HUC-12 Probable Maximum Precipitation (PMP)'. This dataset contains all 3,080 of the 12-digit hydrologic unit code (HUC-12) drainage units covering Kansas in the statewide USGS National Hydrography Dataset (NHD) watershed boundary layer (the extent of which is defined by the HUC-8 regions that intersect Kansas). Each polygon is attributed with probable maximum precipitation (PMP) values from 9

- ArcGIS item: https://www.arcgis.com/home/item.html?id=88a19fcf007a4eabbed5518b32f7919d
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/WBDHU12mod_pmp_v0/FeatureServer
- Layer: `WBDHU12mod_pmp_v0` (`esriGeometryPolygon`)
- Owner: `jkastens_KU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
