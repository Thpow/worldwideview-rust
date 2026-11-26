# Drone Sense Fire Hydrants — Hydrant Inspection

WorldWideView Rust data-source package for `arcgis.cef90ba76461.l0`.

ArcGIS FeatureServer layer 'Hydrant Inspection' from 'DroneSenseFireHydrants'. Fire Hydrants for DroneSense

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cef90ba764614506a661e7032f0c1d1f
- Service: https://services7.arcgis.com/6qzfxgiNv7oGnzvU/arcgis/rest/services/DroneSenseFireHydrants/FeatureServer
- Layer: `Hydrant Inspection` (`esriGeometryPoint`)
- Owner: `WylieTx_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
