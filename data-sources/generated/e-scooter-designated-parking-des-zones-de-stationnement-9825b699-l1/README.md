# E Scooter — Designated Parking / Des zones de stationnement

WorldWideView Rust data-source package for `arcgis.9825b699cba9.l1`.

ArcGIS FeatureServer layer 'Designated Parking / Des zones de stationnement' from 'E_Scooter'. 2026 E-Scooter Program showing deployment area, no ride zones and slow ride zones. Ottawa, Ontario, Canada

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9825b699cba94a91a486d2338b7f4d11
- Service: https://services.arcgis.com/G6F8XLCl5KtAlZ2G/arcgis/rest/services/E_Scooter/FeatureServer
- Layer: `Designated Parking / Des zones de stationnement` (`esriGeometryPoint`)
- Owner: `Plan_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
