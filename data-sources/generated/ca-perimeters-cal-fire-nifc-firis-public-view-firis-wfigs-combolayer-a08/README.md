# CA Perimeters CAL FIRE NIFC FIRIS public view — FIRIS WFIGS ComboLayer (ITS.Calfire)

WorldWideView Rust data-source package for `arcgis.a08ee1d52a1b.l0`.

ArcGIS FeatureServer layer 'FIRIS_WFIGS_ComboLayer' from 'CA Perimeters CAL FIRE NIFC FIRIS public view'. This layer combines three features layers into one service for CAL FIRE's public incident map. Data sources are CAL FIRE Intel Remote Sensing Data, FIRIS wildfire perimeters, and NIFC's WFIGS 2024 Interagency Fire Perimeters to Date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a08ee1d52a1b4ebbb9afe0aa0499d37d
- Service: https://services5.arcgis.com/bz1uwWPKUInZBK94/arcgis/rest/services/CA_Perimeters_NIFC_FIRIS_public_view/FeatureServer
- Layer: `FIRIS_WFIGS_ComboLayer` (`esriGeometryPolygon`)
- Owner: `ITS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
