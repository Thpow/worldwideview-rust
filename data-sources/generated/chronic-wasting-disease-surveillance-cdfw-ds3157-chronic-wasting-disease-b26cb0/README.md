# Chronic Was

WorldWideView Rust data-source package for `arcgis.9c6ad3e22f88.l0`.

ArcGIS FeatureServer layer 'Chronic Wasting Disease Surveillance _ CDFW _ ds3157' from 'Chronic Wasting Disease Surveillance - CDFW [ds3157] - Chronic Wasting Disease Surveillance - CDFW [ds3157]'. This dataset highlights the geographic distribution of deer harvested and sampled for CWD across various hunt zones. By mapping the locations of CWD surveillance activities, this layer offers insights into the prevalence and distribution of CWD within specific regions, aiding in targeted monitoring and management strategies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c6ad3e22f88479bacb713ded21fec13
- Service: https://services2.arcgis.com/Uq9r85Potqm3MfRV/arcgis/rest/services/biosds3157_fpu/FeatureServer
- Layer: `Chronic Wasting Disease Surveillance _ CDFW _ ds3157` (`esriGeometryPolygon`)
- Owner: `cdfwwhl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
