# NMFS ESA Critical Habitat — All critical habitat line 20220404

WorldWideView Rust data-source package for `arcgis.c898337a1072.l0`.

ArcGIS FeatureServer layer 'All_critical_habitat_line_20220404' from 'NMFS ESA Critical Habitat gdb'. The National Marine Fisheries Service (NMFS) developed this geodatabase to standardize its Endangered Species Act (ESA) critical habitat spatial data. See description below for more information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c898337a1072461aacbdd9ac1e67c840
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NMFS_ESA_Critical_Habitat_gdb/FeatureServer
- Layer: `All_critical_habitat_line_20220404` (`esriGeometryPolyline`)
- Owner: `Jennifer.Schultz_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
