# Tornado Zones

WorldWideView Rust data-source package for `arcgis.8c5f8a8abbd6.l1`.

ArcGIS FeatureServer layer 'Tornados 1980-2009' from 'TornadoZones'. Alberta Tornado Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c5f8a8abbd643a5903f4a64081b2e30
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/TornadoZones/FeatureServer
- Layer: `Tornados 1980-2009` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
