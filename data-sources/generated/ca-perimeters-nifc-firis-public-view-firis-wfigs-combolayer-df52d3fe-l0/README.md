# CA Perimeters NIFC FIRIS public view — FIRIS WFIGS ComboLayer

WorldWideView Rust data-source package for `arcgis.df52d3fe4206.l0`.

ArcGIS FeatureServer layer 'FIRIS WFIGS ComboLayer' from 'CA Perimeters NIFC FIRIS public view'. This layer combines three features layers into one service for CAL FIRE's public incident map: https://www.fire.ca.gov/incidents. Data sources are FIRIS wildfire perimeters, NIFC's WFIGS 2024 Interagency Fire Perimeters to Date, and CAL FIRE's Intel Division Flight Data. Original ArcGIS Online Item: https://www.arcgis.com/home/item.html?id=025fb2ea

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df52d3fe420645a3817a241da5871015
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/CA_Perimeters_NIFC_FIRIS_public_view/FeatureServer
- Layer: `FIRIS WFIGS ComboLayer` (`esriGeometryPolygon`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
