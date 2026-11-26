# FW Boundaries — Ondulando Community FW Boundary

WorldWideView Rust data-source package for `arcgis.5ecf9be801fd.l1`.

ArcGIS FeatureServer layer 'Ondulando_Community_FW_Boundary' from 'FW Boundaries'. Preliminary Firewise community-boundary layer file featuring both communities 'Recognized - In Good Standing' and communities 'in development.' Created 9.21.23, not including in-development communities within Oak Park.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ecf9be801fd49c59ccc77dc9796bac3
- Service: https://services6.arcgis.com/y6WcufJ6L9JWKD6c/arcgis/rest/services/FW_Boundaries/FeatureServer
- Layer: `Ondulando_Community_FW_Boundary` (`esriGeometryPolygon`)
- Owner: `max_VRFSC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
