# Missouri DNR Streamgages — Missouri Streamgages

WorldWideView Rust data-source package for `arcgis.47857820eedc.l0`.

ArcGIS FeatureServer layer 'Missouri Streamgages' from 'Missouri DNR Streamgages'. Streamgage observations of stage height contributed by the Missouri Department of Natural Resources.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47857820eedc478da990324c7655b3fc
- Service: https://services5.arcgis.com/SGaxfv2yz6XahOw9/arcgis/rest/services/Missouri_Streamgages/FeatureServer
- Layer: `Missouri Streamgages` (`esriGeometryPoint`)
- Owner: `MoHIC_Open_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
