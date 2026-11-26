# Fishing Access

WorldWideView Rust data-source package for `arcgis.66a2bfcd8c16.l0`.

ArcGIS FeatureServer layer 'Fishing Access' from 'Fishing Access'. New Mexico Fishing Access Points view layer which is part of the NM Fishing Waters Map. This layer provides information about fishing locations throughout New Mexico from various sources. It includes information on fish species available, facilities, accessibility, boat ramps, and general regulations. Anglers are encourage to check with the most cu

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66a2bfcd8c1642b0b9cc5fc6f0acaffc
- Service: https://services2.arcgis.com/CjbW1bVhK4dB3WOa/arcgis/rest/services/Fishing_Access/FeatureServer
- Layer: `Fishing Access` (`esriGeometryPoint`)
- Owner: `keary.howley@dgf.nm.gov_nmdgf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
