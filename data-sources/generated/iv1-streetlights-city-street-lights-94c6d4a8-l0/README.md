# IV1 Streetlights — City Street Lights

WorldWideView Rust data-source package for `arcgis.94c6d4a847d9.l0`.

ArcGIS FeatureServer layer 'City Street Lights' from 'IV1_Streetlights'. This is a feature layer containing the streetlight (non traffic controlling) inventory for the City of Grand Island, Nebraska

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94c6d4a847d940eaaf0a9fbcf79bd65d
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/IV1_Streetlights/FeatureServer
- Layer: `City Street Lights` (`esriGeometryPoint`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
