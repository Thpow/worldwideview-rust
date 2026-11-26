# Proximity Hazard — Proximity Alert

WorldWideView Rust data-source package for `arcgis.864f48e05aed.l0`.

ArcGIS FeatureServer layer 'Proximity Alert' from 'ProximityHazard'. Buffer surrounding a ship.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=864f48e05aed48acaa799c55388e8180
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/ProximityHazard/FeatureServer
- Layer: `Proximity Alert` (`esriGeometryPolygon`)
- Owner: `johnfry10`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
