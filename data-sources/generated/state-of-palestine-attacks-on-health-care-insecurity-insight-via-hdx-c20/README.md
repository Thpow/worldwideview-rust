# State of Palestine

WorldWideView Rust data-source package for `arcgis.cc9678c7cf0c.l0`.

ArcGIS FeatureServer layer 'c20162023optattacksonhealthcareincidentdata_edited2_XYTableToPoint' from 'State of Palestine: Attacks on Health Care (Insecurity Insight via HDX)'. Reported incidents of violence and threats affecting aid operations and health care services in oPT.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc9678c7cf0c4e9383b944aa90328030
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/Attacks_on_Health_Care_view/FeatureServer
- Layer: `c20162023optattacksonhealthcareincidentdata_edited2_XYTableToPoint` (`esriGeometryPoint`)
- Owner: `sdgs.today`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
