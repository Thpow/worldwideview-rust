# Moderate-High Flood Hazard (2050)

WorldWideView Rust data-source package for `arcgis.4359773abfe7.l0`.

ArcGIS FeatureServer layer 'Moderate-High Flood Hazard (2050)' from '2050 Floodplain AC 2021 11 02'. Removed MSL and DFE fields. All starting elevations (the seaward boundary) are the MSL_2100 value.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4359773abfe746f5a8a8fe9e04a425c7
- Service: https://services9.arcgis.com/zow9Ot3ujGSyJI3C/arcgis/rest/services/2050_Floodplain_AC_2021_11_02/FeatureServer
- Layer: `Moderate-High Flood Hazard (2050)` (`esriGeometryPolygon`)
- Owner: `gpei_mrmacmillan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
