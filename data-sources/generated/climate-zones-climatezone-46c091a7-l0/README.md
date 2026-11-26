# Climate Zones — ClimateZone

WorldWideView Rust data-source package for `arcgis.46c091a7e679.l0`.

ArcGIS FeatureServer layer 'ClimateZone' from 'Climate_Zones'. Displays 4 climate zones within service territory.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46c091a7e67940c8bcfdca641aab7fdb
- Service: https://services.arcgis.com/S0EUI1eVapjRPS5e/arcgis/rest/services/Climate_Zones/FeatureServer
- Layer: `ClimateZone` (`esriGeometryPolygon`)
- Owner: `TMcDermott_sempra`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
