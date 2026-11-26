# LRWF Online Map — Populated Places

WorldWideView Rust data-source package for `arcgis.f9e8e78f402d.l0`.

ArcGIS FeatureServer layer 'PopulatedPlaces' from 'LRWF_Online_Map'. Liverpool Range Wind Farm 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9e8e78f402d433881e8b84d6b30f16f
- Service: https://services7.arcgis.com/TPt8kaJUJGSs2VIg/arcgis/rest/services/LRWF_Landowner_Online_Map_20220908/FeatureServer
- Layer: `PopulatedPlaces` (`esriGeometryPoint`)
- Owner: `robert.lewis_Tilt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
