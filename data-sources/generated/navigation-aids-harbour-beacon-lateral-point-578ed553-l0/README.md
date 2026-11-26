# Navigation Aids — Harbour Beacon Lateral point

WorldWideView Rust data-source package for `arcgis.578ed55385e8.l0`.

ArcGIS FeatureServer layer 'Harbour_Beacon_Lateral_point' from 'Navigation Aids'. Buoys and beacons in Casco Bay. Source: NOAA Office of Coast Survey, Electronic Navigation Charts data. Layers downloaded 1/20/2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=578ed55385e8464e87b30b24aba2ffd4
- Service: https://services3.arcgis.com/0UEH6aSHSRlnunGR/arcgis/rest/services/extractedData_harbour_arcmap/FeatureServer
- Layer: `Harbour_Beacon_Lateral_point` (`esriGeometryPoint`)
- Owner: `MattPanfil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
