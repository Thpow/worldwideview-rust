# DirectGov — Broad Rental Market Areas

WorldWideView Rust data-source package for `arcgis.5cac036c747e.l0`.

ArcGIS FeatureServer layer 'BroadRentalMarketAreas' from 'DirectGov'. The VOA have created Broad Rental Market Areas (BRMAs) which they use to examine rent levels in that area to decide the LHA rates for different accommodation sizes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cac036c747e47df82941dc926af962d
- Service: https://services9.arcgis.com/QSxv0T35JuVfMhc8/arcgis/rest/services/DirectGov/FeatureServer
- Layer: `BroadRentalMarketAreas` (`esriGeometryPolygon`)
- Owner: `david.beswick@crosskeyshomes.co.uk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
