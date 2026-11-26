# Runway (morrow planning)

WorldWideView Rust data-source package for `arcgis.f37c4235e098.l0`.

ArcGIS FeatureServer layer 'Runway' from 'Runway'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f37c4235e09843b6bf9504ba79dc31fe
- Service: https://services6.arcgis.com/MQGnkVpUbcAxMorv/arcgis/rest/services/Runway/FeatureServer
- Layer: `Runway` (`esriGeometryPolygon`)
- Owner: `morrow_planning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
