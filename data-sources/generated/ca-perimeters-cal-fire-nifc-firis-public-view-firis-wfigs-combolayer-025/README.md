# CA Perimeters CAL FIRE NIFC FIRIS public view — FIRIS WFIGS ComboLayer

WorldWideView Rust data-source package for `arcgis.025fb2ea05f1.l0`.

ArcGIS FeatureServer layer 'FIRIS WFIGS ComboLayer' from 'CA Perimeters CAL FIRE NIFC FIRIS public view'. This layer combines three features layers into one service for CAL FIRE's public incident map. Data sources are CAL FIRE Intel Remote Sensing Data, FIRIS wildfire perimeters, and NIFC's WFIGS 2026 Interagency Fire Perimeters to Date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=025fb2ea05f14890b2b11573341b5b18
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/CA_Perimeters_NIFC_FIRIS_public_view/FeatureServer
- Layer: `FIRIS WFIGS ComboLayer` (`esriGeometryPolygon`)
- Owner: `ITS.GIS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
