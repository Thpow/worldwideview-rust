# Windfarms in Wales — windfarmwales reproject

WorldWideView Rust data-source package for `arcgis.0036d67f4049.l0`.

ArcGIS FeatureServer layer 'windfarmwales_reproject' from 'Windfarms in Wales'. Locations of existing wind farms in Wales.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0036d67f40494d7fbcf2e58c3ed1fbdc
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/Windfarms__in_Wales/FeatureServer
- Layer: `windfarmwales_reproject` (`esriGeometryPoint`)
- Owner: `Esri_UK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
