# Election Geography Separate School — Voting Locations

WorldWideView Rust data-source package for `arcgis.91677cc506b1.l0`.

ArcGIS FeatureServer layer 'Voting Locations' from 'ElectionGeography_SeparateSchool'. Election Calgary data indicating where Calgary Catholic School Board voting opportunities exist outside the City limits.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91677cc506b14c64884e637e81b8447c
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/ElectionGeography_SeparateSchool/FeatureServer
- Layer: `Voting Locations` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
