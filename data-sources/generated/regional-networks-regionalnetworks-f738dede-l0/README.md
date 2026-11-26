# Regional Networks

WorldWideView Rust data-source package for `arcgis.f738dede660f.l0`.

ArcGIS FeatureServer layer 'RegionalNetworks' from 'Regional Networks'. Feature layer hosted by Office of Intermodal Planning and Investment providing the geographic representation of the VTrans Regional Network travel market.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f738dede660f4d0e824dbb4f76c97557
- Service: https://services6.arcgis.com/V7U0SOtZo77TJV8c/arcgis/rest/services/Regional_Network/FeatureServer
- Layer: `RegionalNetworks` (`esriGeometryPolygon`)
- Owner: `oipi.admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
