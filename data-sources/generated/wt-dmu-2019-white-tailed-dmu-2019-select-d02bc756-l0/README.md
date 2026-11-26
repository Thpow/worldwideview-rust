# WT DMU 2019 — White tailed DMU 2019 select

WorldWideView Rust data-source package for `arcgis.d02bc75643b4.l0`.

ArcGIS FeatureServer layer 'White_tailed_DMU_2019_select' from 'WT_DMU_2019'. White-tailed Deer Management Unit (DMU) boundaries. DMU are the scale at which TPWD monitors white-tailed deer populations. Last Updated 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d02bc75643b44506a42885076b32756a
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/WT_DMU_2019/FeatureServer
- Layer: `White_tailed_DMU_2019_select` (`esriGeometryPolygon`)
- Owner: `nancy.heger@tpwd.texas.gov_TPWD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
