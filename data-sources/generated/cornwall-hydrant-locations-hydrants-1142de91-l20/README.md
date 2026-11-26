# Cornwall Hydrant Locations — Hydrants

WorldWideView Rust data-source package for `arcgis.1142de91ddb3.l20`.

ArcGIS FeatureServer layer 'Hydrants' from 'Cornwall Hydrant Locations'. Hydrant locations and attributes for the City of Cornwall, including hydrant number, ownership, fittings, ports, color, and status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1142de91ddb34082bd3d6d137cfa38e5
- Service: https://services2.arcgis.com/tPtW2sjE3XOR63A7/arcgis/rest/services/Hydrants/FeatureServer
- Layer: `Hydrants` (`esriGeometryPoint`)
- Owner: `cityofcornwall`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
