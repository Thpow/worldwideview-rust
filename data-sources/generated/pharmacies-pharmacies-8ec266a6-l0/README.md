# Pharmacies

WorldWideView Rust data-source package for `arcgis.8ec266a6b443.l0`.

ArcGIS FeatureServer layer 'Pharmacies' from 'PHARMACIES'. Pharmacies with known vaccination services and naloxone provision.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ec266a6b4434b8282e7c92bf02642ca
- Service: https://services.arcgis.com/fLeGjb7u4uXqeF9q/arcgis/rest/services/PHARMACIES/FeatureServer
- Layer: `Pharmacies` (`esriGeometryPoint`)
- Owner: `maps.phl.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
