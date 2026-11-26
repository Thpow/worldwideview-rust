# VT Telecommunication Facilities

WorldWideView Rust data-source package for `arcgis.2de556aa435b.l0`.

ArcGIS FeatureServer layer 'VT Telecommunication Facilities' from 'VT Telecommunication Facilities'. Represent the location of telecommunications (towers and/or antennas) facilities in Vermont.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2de556aa435b44b5ba62c38e8c802b57
- Service: https://services1.arcgis.com/BkFxaEFNwHqX3tAw/arcgis/rest/services/FS_VCGI_OPENDATA_Utility_TELEFAC_point_SP_v1/FeatureServer
- Layer: `VT Telecommunication Facilities` (`esriGeometryPoint`)
- Owner: `Services_VCGI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
