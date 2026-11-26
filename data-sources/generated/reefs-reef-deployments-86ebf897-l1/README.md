# Reefs — Reef Deployments

WorldWideView Rust data-source package for `arcgis.86ebf897df7a.l1`.

ArcGIS FeatureServer layer 'Reef Deployments' from 'Reefs'. Information about the NYSDEC Artificial Reef program: locations and boundaries including locations of deployments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=86ebf897df7a4b508a8ed874c4fc8a3e
- Service: https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Reefs/FeatureServer
- Layer: `Reef Deployments` (`esriGeometryPoint`)
- Owner: `robert.sayers@dec.ny.gov_nysdec`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
