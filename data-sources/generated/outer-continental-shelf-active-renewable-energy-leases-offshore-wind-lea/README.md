# Outer Continental Shelf Active Renewable Energy Leases — Offshore Wind Leases

WorldWideView Rust data-source package for `arcgis.e5a371353b47.l0`.

ArcGIS FeatureServer layer 'Offshore Wind Leases' from 'Outer Continental Shelf Active Renewable Energy Leases'. These data represent the offshore wind leases within the U.S. Outer Continental Shelf (OCS) - federally managed waters within the U.S. Exclusive Economic Zone (EEZ) - managed by the Bureau of Ocean Energy Management. State leases are managed by individual state leasing authorities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5a371353b4744418e57da448dac9471
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Wind_Leases__BOEM_/FeatureServer
- Layer: `Offshore Wind Leases` (`esriGeometryPolygon`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
